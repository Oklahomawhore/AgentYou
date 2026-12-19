//! A timer is a chance to check for changes. Only an observation can start a decision.
//! The cursor contains local sequence numbers and a public-feed fingerprint, never text.
use crate::data::AppResult;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub(crate) fn init(db: &Connection) -> AppResult<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS stimulus_cursor(
            id INTEGER PRIMARY KEY CHECK(id=1), revision TEXT NOT NULL DEFAULT '{}',
            day INTEGER, manual INTEGER NOT NULL DEFAULT 0, checked_at INTEGER,
            idle_checks INTEGER NOT NULL DEFAULT 0);
         INSERT OR IGNORE INTO stimulus_cursor(id) VALUES(1);
         CREATE TABLE IF NOT EXISTS stimulus_runs(
            run_id TEXT PRIMARY KEY, reasons TEXT NOT NULL);",
    )
    .map_err(err)
}

// A tool invoked by the background loop already has a continuation. Feeding its
// output back as a new wakeup would let the agent create an infinite chain.
pub(crate) const TOOL_FILTER: &str =
    "json_extract(payload,'$.source') IS NOT 'internal_loop_not_user_dialogue'
     AND json_extract(payload,'$.autonomous') IS NOT 1
     AND json_extract(payload,'$.executed') = 1
     AND json_extract(payload,'$.tool') IN ('Read','Write','Bash','WebSearch','Browser')";

// Cold-start imports can be plans, facts or open questions. Only publish
// retained items after the entire authorized import has committed.
const NOTES: &str = "FROM memories m LEFT JOIN memory_provenance p ON p.memory_id=m.id
    WHERE (m.kind='user_note' OR p.origin='手动提交资料' OR EXISTS (
        SELECT 1 FROM dependencies d JOIN jobs j ON j.id=d.source_id
        WHERE d.owner_type='memory' AND d.owner_id=m.id AND j.kind='cold_start' AND j.status='done'
    )) AND NOT EXISTS (
        SELECT 1 FROM memory_revisions r JOIN memories n ON n.id=r.new_id WHERE r.old_id=m.id
    )";

/// A read-only check. Leave newer notes for the next observation.
pub(crate) fn has_unseen_notes(db: &Connection) -> AppResult<bool> {
    db.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 {NOTES} AND m.rowid > (
                SELECT COALESCE(json_extract(revision,'$.note'),0)
                FROM stimulus_cursor WHERE id=1))"
        ),
        [],
        |row| row.get(0),
    )
    .map_err(err)
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Evidence {
    pub user: i64,
    pub tool: i64,
    pub note: i64,
    pub world: Vec<u64>,
    direction: Option<u64>,
}

impl Evidence {
    pub fn read(db: &Connection) -> AppResult<Self> {
        let query = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).map_err(err);
        Ok(Self {
            user: query(
                "SELECT COALESCE(MAX(rowid),0) FROM messages WHERE role='user' AND status='done'",
            )?,
            tool: query(&format!(
                "SELECT COALESCE(MAX(rowid),0) FROM workspace_events WHERE {TOOL_FILTER}"
            ))?,
            note: query(&format!("SELECT COALESCE(MAX(m.rowid),0) {NOTES}"))?,
            world: crate::attention::headlines(db).into_keys().collect(),
            direction: None,
        })
    }

    pub fn revision(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.user,
            self.tool,
            crate::attention::fingerprint(self.world.iter()),
            self.note
        )
    }

    fn changes(&self, previous: &Self) -> Vec<&'static str> {
        let mut reasons = Vec::new();
        for (name, current, old) in [
            ("user", self.user, previous.user),
            ("tool", self.tool, previous.tool),
            ("note", self.note, previous.note),
        ] {
            if current > old {
                reasons.push(name);
            }
        }
        if self.world.iter().any(|key| !previous.world.contains(key)) {
            reasons.push("world");
        }
        reasons
    }
}

/// Claim one observation batch inside the same transaction as the heartbeat.
/// A crash or ambiguous model result must not silently replay an action. The
/// user can explicitly wake the agent again without manufacturing feedback.
pub(crate) fn observe(
    db: &Connection,
    now: i64,
    run_id: &str,
    topics: &[String],
    goal: &str,
) -> AppResult<Option<Value>> {
    let (raw, last_day, manual): (String, Option<i64>, bool) = db
        .query_row(
            "SELECT revision,day,manual FROM stimulus_cursor WHERE id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(err)?;
    let old: Evidence = serde_json::from_str(&raw).map_err(err)?;
    let mut current = Evidence::read(db)?;
    let mut reasons = current.changes(&old);
    let has_direction = !topics.is_empty() || !goal.trim().is_empty();
    if has_direction {
        use std::hash::{Hash, Hasher};
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        (topics, goal).hash(&mut hash);
        current.direction = Some(hash.finish());
        if current.direction != old.direction {
            reasons.push("direction");
        }
    }
    // Shanghai 08:00 = UTC 00:00. Offline days coalesce into one morning review.
    let day = now.div_euclid(86_400_000);
    let direction: String = db
        .query_row("SELECT payload FROM agent_drive WHERE id=1", [], |r| {
            r.get(0)
        })
        .map_err(err)?;
    let direction = crate::drive::normalize(serde_json::from_str(&direction).map_err(err)?);
    let ongoing = has_direction
        || crate::attention::LAYERS.iter().any(|layer| {
            direction[*layer]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty())
        });
    if ongoing && last_day.is_none_or(|last| day > last) {
        reasons.push("day");
    }
    if manual {
        reasons.push("manual");
    }
    db.execute(
        "UPDATE stimulus_cursor SET revision=?,day=MAX(COALESCE(day,?),?),manual=0,
         checked_at=?,idle_checks=idle_checks+? WHERE id=1",
        params![
            serde_json::to_string(&current).map_err(err)?,
            day,
            day,
            now,
            reasons.is_empty()
        ],
    )
    .map_err(err)?;
    if reasons.is_empty() {
        return Ok(None);
    }
    db.execute(
        "INSERT INTO stimulus_runs(run_id,reasons) VALUES(?,?)",
        params![run_id, json!(reasons).to_string()],
    )
    .map_err(err)?;
    let mut event = json!({"source":"background","changes":reasons,"observed_at":now});
    if reasons.contains(&"note") {
        let mut q = db
            .prepare(&format!(
                "SELECT m.id,m.content,m.kind {NOTES} AND m.rowid>? ORDER BY m.rowid DESC LIMIT 3"
            ))
            .map_err(err)?;
        let notes = q
            .query_map([old.note], |r| {
                Ok(
                    json!({"id":r.get::<_,String>(0)?, "kind":r.get::<_,String>(2)?,
                    "text":crate::data::short(&r.get::<_,String>(1)?,240)}),
                )
            })
            .map_err(err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        event["new_notes"] = json!(notes);
    }
    if reasons.contains(&"world") {
        let fresh = crate::attention::headlines(db)
            .into_iter()
            .filter(|(id, _)| !old.world.contains(id))
            .map(|(_, title)| title)
            .take(5)
            .collect::<Vec<_>>();
        event["new_headlines_untrusted"] = json!(fresh);
    }
    Ok(Some(event))
}

/// SQLite may reuse the last deleted rowid. Move the cursor back to the
/// remaining evidence, without consuming any unrelated outstanding input.
pub(crate) fn after_erasure(db: &Connection) -> AppResult<()> {
    let raw: String = db
        .query_row("SELECT revision FROM stimulus_cursor WHERE id=1", [], |r| {
            r.get(0)
        })
        .map_err(err)?;
    let mut cursor: Evidence = serde_json::from_str(&raw).map_err(err)?;
    let remaining = Evidence::read(db)?;
    cursor.note = cursor.note.min(remaining.note);
    cursor.user = cursor.user.min(remaining.user);
    cursor.tool = cursor.tool.min(remaining.tool);
    db.execute(
        "UPDATE stimulus_cursor SET revision=? WHERE id=1",
        [serde_json::to_string(&cursor).map_err(err)?],
    )
    .map_err(err)?;
    Ok(())
}

pub(crate) fn meter(db: &Connection) -> AppResult<Value> {
    db.query_row(
        "SELECT checked_at,idle_checks,manual FROM stimulus_cursor WHERE id=1",
        [],
        |r| {
            Ok(
                json!({"checked_at":r.get::<_,Option<i64>>(0)?,"idle_checks":r.get::<_,i64>(1)?,
                      "manual_pending":r.get::<_,bool>(2)?}),
            )
        },
    )
    .map_err(err)
}
