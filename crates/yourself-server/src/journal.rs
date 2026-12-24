use crate::{model::Attention, Plan, Result};
use fs2::FileExt;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
    time::Duration,
};

const DB: &str = "life.sqlite";
const DAY: i64 = 86_400;
const DAILY_LIMIT: i64 = 48;
const CHECK_INTERVAL: i64 = 30 * 60;
const FEED_RETRY_AFTER: i64 = 60 * 60;

fn next_midnight(now: i64) -> i64 {
    now / DAY * DAY + DAY
}

#[derive(Debug, Serialize)]
pub struct Turn {
    pub step: i64,
    pub at: i64,
    pub time: String,
    pub cause: &'static str,
    pub next_at: i64,
    pub model: String,
    pub attention: Option<Attention>,
    pub sights: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update: Option<Value>,
    pub plan: Option<Plan>,
    pub outcome: Value,
}

pub struct Journal {
    db: Connection,
    _writer: File,
}

fn reader(dir: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(dir.join(DB), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(Duration::from_secs(3))?;
    db.execute_batch("PRAGMA trusted_schema=OFF")?;
    Ok(db)
}

pub fn print(dir: &Path, step: Option<i64>, out: &mut impl Write) -> Result<()> {
    let db = reader(dir)?;
    if let Some(id) = step {
        let text = work(&db, id)?.ok_or("no work at that step")?;
        writeln!(out, "{text}")?;
    } else {
        let mut stmt = db.prepare("SELECT entry FROM turns WHERE done ORDER BY id")?;
        for line in stmt.query_map([], |r| r.get::<_, String>(0))? {
            writeln!(out, "{}", line?)?;
        }
    }
    Ok(())
}

fn work(db: &Connection, id: i64) -> Result<Option<String>> {
    Ok(db
        .query_row(
            "SELECT entry->>'$.plan.action.text' FROM turns WHERE id=? AND done
        AND entry->>'$.outcome.kind'='written'",
            [id],
            |r| r.get(0),
        )
        .optional()?)
}

// Early journals used "found" even for an empty list. Interpret these for
// the next decision without altering a single byte of the original record.
fn observed(mut entry: Value) -> Value {
    if entry["outcome"]["kind"] == "found"
        && entry["outcome"]["pages"]
            .as_array()
            .is_some_and(Vec::is_empty)
    {
        entry["outcome"]["kind"] = json!("no_matches");
    }
    entry
}

// A search shows at most four pages. Compare whole records, including
// snippets and duplicate counts, without sorting either observation.
fn reordered(a: &[Value], b: &[Value]) -> bool {
    let count = |xs: &[Value], x: &Value| xs.iter().filter(|v| *v == x).count();
    a.len() == b.len() && a != b && a.iter().all(|x| count(a, x) == count(b, x))
}

fn action_result(t: &Value) -> Value {
    json!({"step":t["step"],"action":t["plan"]["action"],"result":t["outcome"],"update":t["update"]})
}

impl Journal {
    pub fn open(dir: &Path, origin: Option<&str>, parent: Option<&Path>) -> Result<Self> {
        Self::open_at(dir, origin, parent, None)
    }

    /// A fork through step N inherits exactly the completed steps 1..=N.
    pub fn open_at(
        dir: &Path,
        origin: Option<&str>,
        parent: Option<&Path>,
        through: Option<i64>,
    ) -> Result<Self> {
        if origin.is_some() && parent.is_some() {
            return Err("choose a single origin".into());
        }
        if let Some(source) = parent {
            if dir.try_exists()? && dir.canonicalize()? == source.canonicalize()? {
                return Err("choose a --data-dir separate from --fork-from".into());
            }
        }
        // Validate and copy the same snapshot, even if the parent is still
        // running. A missing or pending step must not create a shorter fork.
        let mut source = parent.map(reader).transpose()?;
        let snapshot = source.as_mut().map(Connection::transaction).transpose()?;
        if let Some(step) = through {
            let db = snapshot.as_ref().ok_or("--fork-at requires --fork-from")?;
            if step < 1
                || db.query_row(
                    "SELECT COUNT(*) FROM turns WHERE done AND id BETWEEN 1 AND ?",
                    [step],
                    |r| r.get::<_, i64>(0),
                )? != step
            {
                return Err("fork requires a completed history through the requested step".into());
            }
        }
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.recursive(true).create(dir)?;
        if dir.join(DB).is_symlink() || dir.join("life.sqlite.lock").is_symlink() {
            return Err("use a journal without symlinks".into());
        }
        let writer = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("life.sqlite.lock"))?;
        writer
            .try_lock_exclusive()
            .map_err(|_| "another process holds this journal")?;
        let mut db = Connection::open(dir.join(DB))?;
        db.busy_timeout(Duration::from_secs(3))?;
        db.execute_batch("PRAGMA trusted_schema=OFF;
            CREATE TABLE IF NOT EXISTS point(id INTEGER PRIMARY KEY CHECK(id=1),origin TEXT NOT NULL,inherited INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS checks(id INTEGER PRIMARY KEY CHECK(id=1), earliest INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS turns(id INTEGER PRIMARY KEY, at INTEGER NOT NULL, due INTEGER NOT NULL, done INTEGER NOT NULL, entry TEXT NOT NULL);")?;
        let tx = db.transaction()?;
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM point)", [], |r| r.get(0))?;
        if exists && (origin.is_some() || parent.is_some()) {
            return Err("origin and fork require a fresh journal".into());
        }
        if !exists {
            if let Some(snapshot) = snapshot {
                let seed: String =
                    snapshot.query_row("SELECT origin FROM point WHERE id=1", [], |r| r.get(0))?;
                let mut stmt = snapshot.prepare(
                    "SELECT id,at,due,entry FROM turns WHERE done AND id BETWEEN 1 AND ? ORDER BY id",
                )?;
                let mut rows = stmt.query([through.unwrap_or(i64::MAX)])?;
                while let Some(row) = rows.next()? {
                    tx.execute(
                        "INSERT INTO turns VALUES(?,?,?,1,?)",
                        params![
                            row.get::<_, i64>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, String>(3)?
                        ],
                    )?;
                }
                tx.execute(
                    "INSERT INTO point SELECT 1,?,COALESCE(MAX(id),0) FROM turns",
                    [seed],
                )?;
            } else {
                tx.execute("INSERT INTO point VALUES(1,?,-1)", [origin.unwrap_or("")])?;
            }
        }
        // A claim outlives a process. Don't pay for a second call, or manufacture
        // a finished piece, when the previous result was never committed.
        tx.execute("UPDATE turns SET done=1,entry=json_set(entry,'$.outcome.kind','interrupted') WHERE done=0",[])?;
        tx.commit()?;
        Ok(Self {
            db,
            _writer: writer,
        })
    }

    pub fn work(&self, id: i64) -> Result<Option<String>> {
        work(&self.db, id)
    }

    pub fn entry(&self, id: i64) -> Result<Option<Value>> {
        let row: Option<String> = self
            .db
            .query_row("SELECT entry FROM turns WHERE id=? AND done", [id], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(row.map(|raw| serde_json::from_str(&raw)).transpose()?)
    }

    // Titles make older work discoverable after many turns of reading or rest.
    // Keep the newest step for each exact pair of title and text.
    fn work_titles(&self) -> Result<Value> {
        let mut stmt = self.db.prepare(
            "SELECT id,entry->>'$.plan.action.title',entry->>'$.plan.action.text'
             FROM turns WHERE done AND entry->>'$.outcome.kind'='written' ORDER BY id DESC",
        )?;
        let mut rows = stmt.query([])?;
        let mut seen = HashSet::new();
        let mut titles = Vec::new();
        while let Some(row) = rows.next()? {
            let title: String = row.get(1)?;
            let text: String = row.get(2)?;
            if seen.insert((title.clone(), text)) {
                titles.push(json!({"step":row.get::<_, i64>(0)?,"title":title}));
                if titles.len() == 6 {
                    break;
                }
            }
        }
        Ok(Value::Array(titles))
    }

    // A different title or revision label need not mean different prose.
    // Count only completed works, comparing the entire body verbatim.
    pub(crate) fn same_text(&self, text: &str) -> Result<Option<i64>> {
        Ok(self
            .db
            .query_row(
                "SELECT id FROM turns WHERE done AND entry->>'$.outcome.kind'='written'
               AND entry->>'$.plan.action.text'=? ORDER BY id DESC LIMIT 1",
                [text],
                |row| row.get(0),
            )
            .optional()?)
    }

    // Search only text actually written or read. A plan, failed action or
    // earlier query mentioning the phrase must not become its own evidence.
    // Match the selected heading (section) and skip the directory (sections).
    // A confirmed edit can share a turn with an unrelated action.
    pub(crate) fn find(&self, text: &str) -> Result<Option<i64>> {
        Ok(self
            .db
            .query_row(
                "SELECT id FROM turns WHERE done AND (CASE entry->>'$.outcome.kind'
                WHEN 'written' THEN instr(lower(entry->>'$.plan.action.title'),lower(?1))
                                 OR instr(lower(entry->>'$.plan.action.text'),lower(?1))
                WHEN 'read' THEN instr(lower(entry->>'$.outcome.title'),lower(?1))
                              OR instr(lower(entry->>'$.outcome.section'),lower(?1))
                              OR instr(lower(entry->>'$.outcome.excerpt'),lower(?1))
                ELSE 0 END
                OR instr(lower(entry->>'$.update.article.title'),lower(?1))
                OR instr(lower(entry->>'$.update.article.section'),lower(?1))
                OR instr(lower(entry->>'$.update.article.excerpt'),lower(?1)))
             ORDER BY id DESC LIMIT 1",
                [text],
                |row| row.get(0),
            )
            .optional()?)
    }

    // A question or an aim can explain a miss without turning it into a
    // passage. Only use earlier completed steps, never the current lookup.
    pub(crate) fn phrase_miss(&self, text: &str) -> Result<Value> {
        let (query, aim): (Option<i64>, Option<i64>) = self.db.query_row(
            "SELECT
                (SELECT max(id) FROM turns WHERE done
                 AND entry->>'$.outcome.kind' IN ('found','no_matches')
                 AND entry->>'$.plan.action.query'=?1),
                (SELECT max(id) FROM turns WHERE done
                 AND entry->>'$.outcome.kind' NOT IN ('failed','interrupted','pending')
                 AND entry->>'$.plan.aim'=?1)",
            [text],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let mut miss = json!({"kind":"not_recalled"});
        if let Some(step) = query {
            miss["query_step"] = json!(step);
        }
        if let Some(step) = aim {
            miss["aim_step"] = json!(step);
        }
        Ok(miss)
    }

    // Keep an explicit lookup until a plan is accepted. For other material,
    // allow one failed writer attempt. A second failure drops the extra input
    // in case it was too large. A skipped writer uses no attempt.
    fn resume_observation(&self, step: i64, scene: &mut Value) -> Result<()> {
        let raw: Option<String> = self
            .db
            .query_row(
                "SELECT entry FROM (
                    SELECT id,entry FROM turns WHERE done AND
                        (entry->>'$.update' IS NOT NULL OR
                         (entry->>'$.attention' IS NOT 'rest' AND
                          (entry->>'$.outcome.kind' IS NOT 'failed' OR entry->>'$.plan' IS NOT NULL)))
                    ORDER BY id DESC LIMIT 1
                ) AS prior WHERE entry->>'$.outcome.kind'='recalled' OR (
                    (entry->>'$.attention'='rest' OR
                     (entry->>'$.update' IS NOT NULL AND entry->>'$.outcome.kind'='failed'
                      AND entry->>'$.plan' IS NULL) OR
                     (id < ? AND entry->>'$.outcome.kind' IN ('written','read','found','no_matches','not_recalled')))
                    AND ((entry->>'$.outcome.kind'='not_recalled' AND
                          COALESCE(entry->>'$.outcome.aim_step',entry->>'$.outcome.query_step') IS NOT NULL)
                         OR NOT EXISTS (SELECT 1 FROM turns WHERE done AND id>=prior.id
                                        AND entry->>'$.outcome.kind'='failed'
                                        AND json_type(entry,'$.attention') IS NOT 'null'
                                        LIMIT 1 OFFSET 1))
                )",
                [step - 1],
                |r| r.get(0),
            )
            .optional()?;
        let Some(raw) = raw else { return Ok(()) };
        let mut turn = observed(serde_json::from_str(&raw)?);
        // Only a pending edit can reach this point from a skipped turn.
        let paused = turn["attention"] == "rest" || turn["outcome"]["kind"] == "failed";
        let recalled = turn["outcome"]["kind"] == "recalled";
        // A lookup can share a step with the edit that prompted it. After a
        // pause, last no longer carries that edit alongside the older text.
        let pending_edit = turn["step"] != step - 1 && turn["update"].is_object();
        if !paused && (!recalled || pending_edit) {
            let mut result = action_result(&turn);
            result["observed_at"] = turn["time"].take();
            scene["before_pause"] = result;
            if !recalled {
                return Ok(());
            }
        }
        let source = if paused { "update" } else { "outcome" };
        let step = turn[source]["step"].as_i64().ok_or("missing source step")?;
        let Some(older) = self.entry(step)?.map(observed) else {
            return Ok(());
        };
        if paused {
            let mut change = turn["update"].take();
            change["observed_at"] = turn["time"].take();
            change["observed_step"] = turn["step"].take();
            change["previous_excerpt"] = older["outcome"]["excerpt"].clone();
            scene["while_paused"] = change;
        } else {
            scene["recalled"] = action_result(&older);
            if older["outcome"]["kind"] == "written" {
                self.earlier_works(&turn, &older, scene)?;
            }
            // A numbered recall asks about a past decision. Keep its intent
            // separate from today's purpose and from searchable evidence.
            if turn["plan"]["action"]["kind"] == "recall" {
                // A wake has a time even without a fresh feed. As on the
                // original turn, keep the journal label "birth" out of view.
                scene["recalled"]["observed_at"] = older["time"].clone();
                if matches!(
                    older["cause"].as_str(),
                    Some("due" | "day" | "fork" | "revision")
                ) {
                    scene["recalled"]["cause"] = older["cause"].clone();
                }
                if matches!(
                    older["attention"].as_str(),
                    Some("continue" | "change" | "rest" | "open")
                ) {
                    scene["recalled"]["attention"] = older["attention"].clone();
                }
                if older["sights"].is_object() {
                    scene["recalled"]["sights"] = older["sights"].clone();
                }
                for key in ["aim", "next", "method"] {
                    if let Some(text) = older["plan"][key].as_str() {
                        scene["recalled"]["intent"][key] =
                            json!(text.chars().take(300).collect::<String>());
                    }
                }
            }
        }
        Ok(())
    }

    // Keep what was open just before this lookup. Two earlier pieces and
    // the requested one share a single body budget. Never clip an edition.
    fn earlier_works(&self, lookup: &Value, current: &Value, scene: &mut Value) -> Result<()> {
        let (Some(end), Some(text)) = (
            lookup["step"].as_i64(),
            current["plan"]["action"]["text"].as_str(),
        ) else {
            return Ok(());
        };
        let mut used = text.chars().count();
        let mut seen = HashSet::from([current["step"].clone()]);
        let mut works = Vec::new();
        for id in (1..end).rev().take(2) {
            let Some(mut prior) = self.entry(id)? else {
                break;
            };
            let opened = prior["outcome"]["kind"] == "recalled";
            if opened {
                let Some(step) = prior["outcome"]["step"].as_i64() else {
                    break;
                };
                let Some(work) = self.entry(step)? else { break };
                prior = work;
            }
            if prior["outcome"]["kind"] != "written" || !seen.insert(prior["step"].clone()) {
                break;
            }
            let action = &prior["plan"]["action"];
            let Some(body) = action["text"].as_str() else {
                break;
            };
            used += body.chars().count();
            if used > crate::MAX_TEXT {
                break;
            }
            works.push(json!({"step":prior["step"],"action":action,"result":prior["outcome"]}));
            // Include a piece written immediately before the lookups, then stop.
            if !opened {
                break;
            }
        }
        if !works.is_empty() {
            scene["earlier_works"] = Value::Array(works);
        }
        Ok(())
    }

    /// Annotate the visible record and return at most one earlier reading option.
    pub(crate) fn page_history(&self, view: &mut Value) -> Result<Option<Value>> {
        let Some(step) = view["step"].as_i64() else {
            return Ok(None);
        };
        let result = &view["result"];
        if result["kind"] == "written" {
            if let Some(title) = view["action"]["title"].as_str() {
                // Keep the latest list, but offer a link only if every matching
                // title through the date of the work pointed to the same page.
                let (prior, page): (Option<i64>, Option<String>) = self.db.query_row(
                    "SELECT max(t.id), CASE WHEN count(DISTINCT p.value->'$.page')=1
                                           THEN max(p.value->'$.page') END
                     FROM turns t, json_each(t.entry,'$.sights.pages') p
                     WHERE t.done AND t.id<=? AND p.type='object'
                       AND json_type(p.value,'$.page')='integer' AND p.value->>'$.title'=?",
                    params![step, title],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                let link = page
                    .and_then(|s| s.parse::<u64>().ok())
                    .filter(|&id| id != 0)
                    .map(|id| json!({"page":id,"title":title}));
                if let Some(listing) = prior {
                    view["same_title_feed_step"] = json!(listing);
                }
                return Ok(link);
            }
            return Ok(None);
        }
        if result["kind"] != "found" {
            return Ok(None);
        }
        // Compare page IDs as JSON, not titles or rounded SQLite numbers.
        // These pointers stop before the search, even during recall.
        let mut stmt = self.db.prepare(
            "WITH seen(step,page,source) AS (
                 SELECT t.id, p.value->'$.page', 'search_step'
                 FROM turns t, json_each(t.entry,'$.outcome.pages') p
                 WHERE t.done AND t.id<?1 AND p.type='object' AND t.entry->>'$.outcome.kind'='found'
                 UNION ALL
                 SELECT id, entry->'$.outcome.page', 'read_step' FROM turns
                 WHERE done AND id<?1 AND entry->>'$.outcome.kind'='read'
                 UNION ALL
                 SELECT id, entry->'$.update.article.page', 'read_step' FROM turns
                 WHERE done AND id<?1 AND entry->>'$.update.article.page' IS NOT NULL
             )
             SELECT page,source,max(step) FROM seen
             WHERE page IN (SELECT value->'$.page' FROM json_each(?2)
                            WHERE type='object' AND json_type(value,'$.page')='integer')
             GROUP BY page,source",
        )?;
        let mut rows = stmt.query(params![step, result["pages"].to_string()])?;
        while let Some(row) = rows.next()? {
            let page: String = row.get(0)?;
            let source: String = row.get(1)?;
            view["page_history"][page][source] = json!(row.get::<_, i64>(2)?);
        }
        Ok(None)
    }

    // A phrase miss stays a miss. An old article whose entire title occurs
    // between spaces in the query is a separate observation, with its source.
    fn earlier_read(&self, scene: &Value) -> Result<Option<Value>> {
        let last = &scene["last"];
        // If a heading was unavailable, keep the actual earlier page in view.
        // Only the exact title can recover a section's source.
        let retry = last["result"]["kind"] == "failed" && last["action"]["section"].is_string();
        let cue = if retry {
            last["action"]["title"].as_str()
        } else if scene["repeated_search"] == true {
            last["action"]["query"].as_str()
        } else if last["result"]["kind"] == "not_recalled" {
            last["action"]["text"].as_str()
        } else {
            None
        };
        let Some(query) = cue else { return Ok(None) };
        // An edit that woke us is also a reading, even if we then wrote
        // something or opened another article in the same turn.
        let found: Option<(i64, String)> = self
            .db
            .query_row(
                "WITH articles(step, title, article, chosen) AS (
                     SELECT id, entry->>'$.outcome.title', entry->'$.outcome', 1
                     FROM turns WHERE done AND entry->>'$.outcome.kind'='read'
                     UNION ALL
                     SELECT id, entry->>'$.update.article.title', entry->'$.update.article', 0
                     FROM turns WHERE done AND entry->>'$.update.article.title' IS NOT NULL
                 )
                 SELECT step, article FROM articles
                 WHERE CASE WHEN ?2 THEN title=?1
                     ELSE instr(' ' || lower(?1) || ' ', ' ' || lower(title) || ' ') END
                 ORDER BY step DESC, article->>'$.revision' DESC, chosen DESC LIMIT 1",
                params![query, retry],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((step, raw)) = found else {
            return Ok(None);
        };
        let result: Value = serde_json::from_str(&raw)?;
        Ok(Some(json!({"step":step,"result":result})))
    }

    // Compare page identities, even across a rename. A copied or cached
    // observation from this UTC day is not an earlier day's baseline.
    pub(crate) fn compare_feed(&self, now: i64, today: &mut Value) -> Result<()> {
        let Some(pages) = today["pages"].as_array() else {
            return Ok(());
        };
        let prior: Option<(i64, String, String)> = self
            .db
            .query_row(
                "SELECT id,entry->>'$.time',entry->'$.sights.pages' FROM turns
             WHERE done AND at<? AND json_array_length(entry,'$.sights.pages')>0
             ORDER BY id DESC LIMIT 1",
                [now / DAY * DAY],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if let Some((step, time, raw)) = prior {
            let old: Vec<Value> = serde_json::from_str(&raw)?;
            let mut shared = Vec::new();
            for id in pages.iter().filter_map(|page| page["page"].as_u64()) {
                if !shared.contains(&id) && old.iter().any(|page| page["page"] == id) {
                    shared.push(id);
                }
            }
            today["previous"] =
                json!({"step":step,"observed_at":time,"also_listed_page_ids":shared});
        }
        Ok(())
    }

    pub fn due(&self) -> Result<i64> {
        Ok(self.db.query_row(
            "SELECT COALESCE((SELECT due FROM turns ORDER BY id DESC LIMIT 1),0)",
            [],
            |r| r.get(0),
        )?)
    }

    // Only the last successful read can request a check. Never inherit a
    // pending watch. Reserve the interval before I/O so restarts cannot poll faster.
    pub(crate) fn reserve_check(&self, now: i64) -> Result<Option<(i64, u64, u64)>> {
        let watched = self
            .db
            .query_row(
                "SELECT id,entry->>'$.outcome.page',entry->>'$.outcome.revision' FROM turns
             WHERE id=(SELECT MAX(id) FROM turns) AND id>(SELECT inherited FROM point)
             AND done AND at<=? AND due>? AND COALESCE((SELECT earliest FROM checks),0)<=?
             AND entry->>'$.outcome.kind'='read' AND entry->>'$.plan.action.watch'=1",
                [now - CHECK_INTERVAL, now, now],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        if watched.is_some() {
            if self.turns_today(now)? >= DAILY_LIMIT {
                return Ok(None);
            }
            self.db.execute(
                "INSERT OR REPLACE INTO checks VALUES(1,?)",
                [now + CHECK_INTERVAL],
            )?;
        }
        Ok(watched)
    }

    pub(crate) fn claim(
        &self,
        now: i64,
        model: String,
        update: Option<Value>,
    ) -> Result<Option<Turn>> {
        let (last, at, due, done): (i64, i64, i64, bool) = self
            .db
            .query_row(
                "SELECT id,at,due,done FROM turns ORDER BY id DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?
            .unwrap_or((0, 0, 0, true));
        let inherited: i64 = self
            .db
            .query_row("SELECT inherited FROM point", [], |r| r.get(0))?;
        let cause = if !done || now < at {
            return Ok(None);
        } else if last == inherited {
            "fork"
        } else if last == 0 {
            "birth"
        } else if now / DAY > at / DAY {
            "day"
        } else if now >= due {
            "due"
        } else if update.as_ref().is_some_and(|u| u["step"] == last) {
            "revision"
        } else {
            return Ok(None);
        };
        let time = self.db.query_row(
            "SELECT strftime('%Y-%m-%dT%H:%M:%SZ',?,'unixepoch')",
            [now],
            |r| r.get(0),
        )?;
        let turn = Turn {
            step: last + 1,
            at: now,
            time,
            cause,
            next_at: self.deadline(now, 60, 1)?,
            model,
            attention: None,
            sights: Value::Null,
            update,
            plan: None,
            outcome: json!({"kind":"pending"}),
        };
        self.db.execute(
            "INSERT INTO turns VALUES(?,?,?,0,?)",
            params![turn.step, now, turn.next_at, serde_json::to_string(&turn)?],
        )?;
        Ok(Some(turn))
    }

    fn turns_today(&self, now: i64) -> Result<i64> {
        // Claims never move backward in time. The newest 48 non-inherited
        // turns suffice to check the daily limit, even with a pending claim.
        Ok(self.db.query_row(
            "SELECT COUNT(*) FROM (
                SELECT at FROM turns WHERE id>(SELECT inherited FROM point)
                ORDER BY id DESC LIMIT ?2
             ) WHERE at>=?1",
            [now / DAY * DAY, DAILY_LIMIT],
            |r| r.get(0),
        )?)
    }

    fn deadline(&self, now: i64, minutes: u32, claiming: i64) -> Result<i64> {
        let midnight = next_midnight(now);
        Ok(if self.turns_today(now)? + claiming >= DAILY_LIMIT {
            midnight
        } else {
            (now + i64::from(minutes) * 60).min(midnight)
        })
    }

    // The current claim already counts toward today's limit.
    pub(crate) fn rest_seconds(&self, now: i64) -> Result<i64> {
        Ok(self.deadline(now, crate::SYSTEM_ONE_REST_MINUTES, 0)? - now)
    }

    pub(crate) fn finish(&self, turn: &mut Turn, minutes: u32) -> Result<()> {
        turn.next_at = self.deadline(turn.at, minutes, 0)?;
        self.save(turn, true)
    }

    pub(crate) fn save(&self, turn: &Turn, done: bool) -> Result<()> {
        let rows = self.db.execute(
            "UPDATE turns SET done=?,due=?,entry=? WHERE id=? AND done=0",
            params![done, turn.next_at, serde_json::to_string(turn)?, turn.step],
        )?;
        if rows != 1 {
            return Err("turn already settled".into());
        }
        Ok(())
    }

    // An omitted or failed proposal leaves the method in place. Repeating
    // it points to a newer outcome but need not mean the method is new.
    fn active_method(&self) -> Result<Option<Value>> {
        let mut stmt = self.db.prepare(
            "SELECT id,entry->>'$.plan.method' FROM turns WHERE done
             AND json_type(entry,'$.plan.method')='text' AND entry->>'$.outcome.kind'!='failed'
             ORDER BY id DESC",
        )?;
        let mut rows = stmt.query([])?;
        let Some(row) = rows.next()? else {
            return Ok(None);
        };
        let text: String = row.get(1)?;
        if text.is_empty() {
            return Ok(None);
        }
        let latest: i64 = row.get(0)?;
        let mut first = latest;
        while let Some(row) = rows.next()? {
            if row.get_ref(1)?.as_str()? != text {
                break;
            }
            first = row.get(0)?;
        }
        let hypothesis: String = text.chars().take(300).collect();
        let mut method = json!({"from_step":latest - 1,"hypothesis":hypothesis});
        if first != latest {
            method["active_since_step"] = json!(first);
        }
        Ok(Some(method))
    }

    pub(crate) fn scene(&self, current: &Turn) -> Result<(Value, Vec<Value>)> {
        let (origin, inherited): (String, i64) =
            self.db
                .query_row("SELECT origin,inherited FROM point", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        let mut scene = json!({"utc":current.time,"step":current.step,
            "seconds_to_midnight":next_midnight(current.at) - current.at,
            "origin":origin,"today":current.sights,"update":current.update});
        // A fork's first wake passes. Its copied history stays with it.
        if inherited > 0 {
            scene["inherited_through_step"] = json!(inherited);
        }
        if current.step >= DAILY_LIMIT && self.turns_today(current.at)? >= DAILY_LIMIT {
            scene["last_turn_today"] = json!(true);
        }
        // Keep "birth" in the journal. Models took that label as a writing topic.
        if current.cause != "birth" {
            scene["cause"] = json!(current.cause);
        }
        if matches!(current.cause, "due" | "revision") {
            // The parent's feed is history. Reuse only our own observation.
            let cached: Option<(i64, String)> = self
                .db
                .query_row(
                    "SELECT at,entry->'$.sights' FROM turns WHERE done AND at>=?
                 AND id>(SELECT inherited FROM point) AND json_type(entry,'$.sights')='object'
                 ORDER BY id DESC LIMIT 1",
                    [current.at / DAY * DAY],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            if let Some((at, raw)) = cached {
                let sights: Value = serde_json::from_str(&raw)?;
                // Expiry permits a fresh observation. It never schedules a turn.
                if sights.get("unavailable").is_none() || current.at - at < FEED_RETRY_AFTER {
                    scene["today"] = sights;
                    scene["today"]["observed_seconds_ago"] = json!(current.at - at);
                }
            }
        }
        // A long outage or a series of Jev rests should not evict the last
        // deliberate direction with the short recent-history window.
        let purpose: Option<(i64, String, String)> = self
            .db
            .query_row(
                "SELECT id,substr(entry->>'$.plan.aim',1,300),substr(entry->>'$.plan.next',1,300)
             FROM turns WHERE done
             AND json_type(entry,'$.plan')='object' AND entry->>'$.outcome.kind'!='failed'
             ORDER BY id DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        if let Some((step, aim, next)) = purpose {
            scene["purpose"] = json!({"aim":aim,"next":next});
            if step < current.step - 1 {
                scene["purpose"]["recorded_step"] = json!(step);
            }
        }
        if let Some(method) = self.active_method()? {
            scene["method"] = method;
        }
        self.resume_observation(current.step, &mut scene)?;
        // Only skip turns that demonstrably never reached the writer. A
        // later attempt or interruption ends the deferral, even on failure.
        let feedback = self
            .db
            .query_row(
                "SELECT id,entry->>'$.outcome.error' FROM (
                SELECT id,entry FROM turns WHERE done AND entry->>'$.attention' IS NOT 'rest'
                    AND (entry->>'$.outcome.kind' IS NOT 'failed'
                         OR json_type(entry,'$.attention') IS NOT 'null')
                ORDER BY id DESC LIMIT 1
             ) WHERE id<? AND entry->>'$.outcome.kind'='failed'
                 AND entry->>'$.attention' IN ('open','continue','change')
                 AND json_type(entry,'$.outcome.error')='text'",
                [current.step - 1],
                |r| Ok(json!({"step":r.get::<_,i64>(0)?, "error":r.get::<_,String>(1)?})),
            )
            .optional()?;
        if let Some(reason) = feedback {
            scene["previous_failure"] = reason;
        }
        scene["works"] = self.work_titles()?;
        // Only a committed piece or an actual read can be found by phrase.
        // A search result, an intention or an empty journal has no such text.
        let has_text: bool = self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM turns WHERE done
             AND entry->>'$.outcome.kind' IN ('read','written'))",
            [],
            |r| r.get(0),
        )?;
        scene["has_text"] = json!(has_text);
        let mut index: Vec<Value> = Vec::new();
        let mut searches = Vec::new();
        let mut results = HashMap::new();
        let mut offered = HashSet::new();
        let mut same_passages = current.update.is_none();
        let mut misses = HashMap::new();
        // Keep every outcome. Quoting the same aim sixteen times can drown
        // out the latest choice without telling the model anything new.
        let mut aims = HashSet::new();
        let mut stmt = self
            .db
            .prepare("SELECT entry,at,due FROM turns WHERE done ORDER BY id DESC LIMIT 16")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let mut t = observed(serde_json::from_str(&row.get::<_, String>(0)?)?);
            // Search listings and recalls don't add text for a local lookup.
            same_passages &= t["update"].is_null()
                && !matches!(t["outcome"]["kind"].as_str(), Some("written" | "read"));
            if index.is_empty() {
                // A copied step has an age, but its alarm belongs to the parent.
                // Use the stored deadline, which may differ from the requested delay.
                let previous: i64 = row.get(1)?;
                let due: i64 = row.get(2)?;
                let mut timing = json!({"elapsed_seconds":current.at.abs_diff(previous)});
                if current.cause != "fork" {
                    timing["requested_minutes"] = t["plan"]["minutes"].clone();
                    if current.at > due {
                        timing["late_by_seconds"] = json!(current.at.abs_diff(due));
                    } else if current.at < due {
                        timing["early_by_seconds"] = json!(current.at.abs_diff(due));
                    }
                }
                scene["timing"] = timing;
                // A paused edit is already shown with both excerpts.
                if scene["while_paused"]["observed_step"] == t["step"] {
                    t["update"].take();
                }
                scene["last"] = action_result(&t);
            } else if let (Some(latest), Some(pages)) = (
                scene["last"]["result"]["pages"].as_array(),
                t["outcome"]["pages"].as_array(),
            ) {
                if index[0].get("reordered_results_from").is_none() && reordered(latest, pages) {
                    index[0]["reordered_results_from"] = t["step"].clone();
                }
                // Empty lists share no page. Only consecutive ones count.
                if index.len() == 1 && latest.is_empty() && pages.is_empty() {
                    scene["repeated_search"] = json!(true);
                }
            }
            // Walking backwards, each list points to the nearest later copy.
            // Mark that copy even if something else has happened since.
            if let Some(pages) = t["outcome"]["pages"].as_array().filter(|p| !p.is_empty()) {
                if let Some(newer) = results.insert(pages.clone(), index.len()) {
                    index[newer]["same_results_as"] = t["step"].clone();
                    if newer == 0 {
                        scene["repeated_search"] = json!(true);
                    }
                }
            }
            let action = &t["plan"]["action"];
            let mut summary = json!({"step":t["step"], "result":t["outcome"]["kind"]});
            if let Some(aim) = t["plan"]["aim"].as_str() {
                let excerpt = aim.chars().take(80).collect::<String>();
                if aims.insert(excerpt.clone()) {
                    summary["aim"] = json!(excerpt);
                }
            }
            if let Some(title) = t["outcome"].get("title").or_else(|| action.get("title")) {
                summary["title"] = title.clone();
            }
            if let Some(section) = t["outcome"].get("section") {
                summary["section"] = section.clone();
            }
            if let Some(step) = t["outcome"].get("same_text_as") {
                summary["same_text_as"] = step.clone();
            }
            // Distinguish a lookup from a work. Its target may itself be a
            // lookup, so keep the actual step rather than following a chain.
            if action["kind"] == "find" {
                summary["phrase"] = action["text"].clone();
                if same_passages && t["outcome"]["kind"] == "not_recalled" {
                    misses
                        .entry(action["text"].clone())
                        .or_insert_with(Vec::new)
                        .push(index.len());
                }
            }
            if t["outcome"]["kind"] == "recalled" {
                summary["recalled_step"] = t["outcome"]["step"].clone();
            }
            if let Some(query) = action.get("query") {
                summary["query"] = query.clone();
                if let Some(pages) = t["outcome"]["pages"].as_array() {
                    summary["matches"] = json!(pages.len());
                    if let Some(prior) = t["outcome"].get("same_results_as") {
                        summary["same_results_as"] = prior.clone();
                    }
                }
            }
            // Rank and snippet changes matter to the observation above,
            // but a second list earns its place only by adding a title or ID.
            if searches.len() < 2 && t["outcome"]["kind"] == "found" {
                let count = offered.len();
                for page in t["outcome"]["pages"].as_array().into_iter().flatten() {
                    if let (Some(id), Some(title)) = (page["page"].as_u64(), page["title"].as_str())
                    {
                        offered.insert((id, title.to_owned()));
                    }
                }
                if offered.len() > count {
                    searches.push(t["outcome"].take());
                }
            }
            index.push(summary);
        }
        if has_text {
            if let Some(read) = self.earlier_read(&scene)? {
                scene["earlier_read"] = read;
            }
        }
        // Keep the step and outcome for every miss. The last action and
        // explicit recall still show the exact query. Repeated misses stay
        // brief when a later action brings a different result into view.
        for run in index.chunk_by_mut(|a, b| {
            a["result"] == "not_recalled"
                && b["result"] == "not_recalled"
                && a["phrase"].is_string()
                && a["phrase"] == b["phrase"]
        }) {
            if run.len() < 2 {
                continue;
            }
            run[0]["same_phrase_misses"] = json!(run.len());
            if run[0]["step"] == scene["last"]["step"] {
                if let Some(view) = scene.as_object_mut() {
                    view.remove("purpose");
                    view.remove("method");
                }
            }
            for entry in run.iter_mut().filter_map(Value::as_object_mut) {
                entry.remove("phrase");
                entry.remove("aim");
            }
        }
        // Count retries separated by other actions. Leave the exact phrase
        // in last, or in its most recent summary after another turn.
        for group in misses.values() {
            let latest = group[0];
            if group.get(1).is_some_and(|&older| older > latest + 1) {
                index[latest]["same_phrase_misses_on_unchanged_text"] = json!(group.len());
                for &i in group.iter().skip(usize::from(latest != 0)) {
                    if let Some(row) = index[i].as_object_mut() {
                        row.remove("phrase");
                    }
                }
            }
        }
        scene["recent_newest_first"] = json!(index);
        Ok((scene, searches))
    }
}
