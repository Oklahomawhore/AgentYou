//! One process, one history. A clock or a fork starts a turn. No inbox.
pub mod journal;
pub mod model;
pub mod world;

use journal::{Journal, Turn};
use model::{Attention, Models};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use world::World;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub aim: String,
    pub next: String,
    /// A tentative working habit based on the preceding outcome. Omission
    /// keeps it; an empty string retires it without destroying earlier editions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    pub minutes: u32,
    pub action: Action,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Search {
        query: String,
    },
    Read {
        title: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        section: Option<String>,
        /// Allow this article to wake the process early, until the next turn.
        #[serde(default)]
        watch: bool,
    },
    Write {
        title: String,
        text: String,
        revises: Option<i64>,
    },
    Recall {
        step: i64,
    },
    Find {
        text: String,
    },
    Rest {},
}

// Explanatory notes have a small reading budget, separate from the
// maximum size of text we accept into the journal.
const MAX_TEXT: usize = 4_000;
const MAX_MINUTES: u32 = 1440;
const SYSTEM_ONE_REST_MINUTES: u32 = 360;

fn bounded(value: &str, max: usize) -> bool {
    value.chars().count() <= max && valid_text(value)
}

fn valid_text(value: &str) -> bool {
    !value.trim().is_empty()
        && !value
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
}

// Give the next decision a length and a limit, never the rejected words.
fn checked_text(field: &str, value: &str, limit: usize) -> Result<bool> {
    let length = value.chars().count();
    if length > limit {
        return Err(format!("{field} was {length} characters. Use at most {limit}.").into());
    }
    Ok(valid_text(value))
}

fn visible_works(scene: &Value) -> impl Iterator<Item = (i64, &str)> {
    ["last", "recalled", "before_pause"]
        .into_iter()
        .map(move |key| &scene[key])
        .chain(scene["earlier_works"].as_array().into_iter().flatten())
        .filter_map(|item| {
            if item["result"]["kind"] != "written" {
                return None;
            }
            Some((item["step"].as_i64()?, item["action"]["text"].as_str()?))
        })
}

impl Plan {
    fn check(&self, history: &Journal, scene: &Value) -> Result<()> {
        if !bounded(&self.aim, MAX_TEXT)
            || !bounded(&self.next, MAX_TEXT)
            || !(1..=MAX_MINUTES).contains(&self.minutes)
        {
            return Err("invalid aim, next thought or return time".into());
        }
        if let Some(method) = &self.method {
            if scene["last"].is_null() || (!method.is_empty() && !bounded(method, MAX_TEXT)) {
                return Err(
                    "a change of method requires a previous outcome and a valid note".into(),
                );
            }
        }
        let web = scene["web"] == true;
        let allowed = match &self.action {
            Action::Search { query } => {
                web && checked_text("Search query", query, 100)? && !query.contains(['\r', '\n'])
            }
            Action::Read { title, section, .. } => {
                web && bounded(title, 120) && section.as_ref().is_none_or(|s| bounded(s, 120))
            }
            Action::Write {
                title,
                text,
                revises,
            } => {
                checked_text("Work title", title, 120)?
                    && checked_text("Work text", text, MAX_TEXT)?
                    && match revises {
                        None => true,
                        Some(step) => visible_works(scene).any(|(id, text_before)| {
                            id == *step && text_before.trim() != text.trim()
                        }),
                    }
            }
            Action::Recall { step } => history.entry(*step)?.is_some(),
            Action::Find { text } => checked_text("Find phrase", text, 120)?,
            Action::Rest {} => true,
        };
        if !allowed {
            return Err("action unavailable, malformed or missing its source".into());
        }
        Ok(())
    }
}

/// Every effect here is a read. A work comes into existence only when its text
/// and its receipt commit together in the journal. The model cannot set receipts.
async fn act(
    history: &Journal,
    world: &World,
    plan: &Plan,
    options: &std::collections::BTreeMap<String, world::Page>,
) -> Result<Value> {
    match &plan.action {
        Action::Search { query } => world.search(query).await,
        Action::Read { title, section, .. } => {
            let page = options
                .get(title)
                .ok_or("title unavailable, choose from read_actions or search first")?;
            if let Some(name) = section {
                if !page.sections.contains(name) {
                    return Err(
                        "no such section, choose a heading from sections or another action".into(),
                    );
                }
            }
            world.read(page.id, section.as_deref()).await
        }
        Action::Write { text, .. } => {
            let mut receipt = json!({"kind":"written"});
            if let Some(step) = history.same_text(text)? {
                receipt["same_text_as"] = json!(step);
            }
            Ok(receipt)
        }
        Action::Recall { step } => Ok(json!({"kind":"recalled","step":step})),
        Action::Find { text } => Ok(match history.find(text)? {
            Some(step) => json!({"kind":"recalled","step":step}),
            None => history.phrase_miss(text)?,
        }),
        Action::Rest {} => Ok(json!({"kind":"rested"})),
    }
}

async fn decide(history: &Journal, turn: &mut Turn, world: &World, models: &Models) -> Result<u32> {
    let (mut scene, mut listings) = history.scene(turn)?;
    if world.online() {
        if scene["today"].is_null() {
            turn.sights = match world.today(&turn.time).await {
                Ok(value) => value,
                Err(e) => json!({"unavailable":e.to_string()}),
            };
            // Keep the observation if interrupted while waiting for a model.
            // The turn stays pending and cannot yet be copied into a fork.
            history.save(turn, false)?;
            scene["today"] = turn.sights.clone();
        }
        history.compare_feed(turn.at, &mut scene["today"])?;
    }
    scene["web"] = json!(world.online());
    let attention = models
        .attend(&scene, || history.rest_seconds(turn.at))
        .await?;
    turn.attention = Some(attention);
    if attention == Attention::Rest {
        turn.outcome = json!({"kind":"rested"});
        return Ok(SYSTEM_ONE_REST_MINUTES);
    }
    scene["attention"] = json!(attention);
    for key in ["last", "before_pause", "recalled"] {
        if let Some(view) = scene.get_mut(key) {
            listings.extend(history.page_history(view)?);
        }
    }
    let options = world::read_options(&scene, &listings);
    if world.online() {
        let mut actions: Vec<_> = options
            .keys()
            .map(|title| json!({"kind":"read","title":title}))
            .collect();
        for (title, page) in &options {
            actions.extend(
                page.sections
                    .iter()
                    .map(|name| json!({"kind":"read","title":title,"section":name})),
            );
        }
        scene["read_actions"] = Value::Array(actions);
    }
    let plan = models.choose(&scene).await?;
    plan.check(history, &scene)?;
    let minutes = plan.minutes;
    let result = act(history, world, &plan, &options).await;
    turn.plan = Some(plan);
    turn.outcome = result?;
    // Compare only what was visible, including order and snippets.
    if turn.outcome["kind"] == "found" && turn.outcome["pages"] == scene["last"]["result"]["pages"]
    {
        turn.outcome["same_results_as"] = scene["last"]["step"].clone();
    }
    // Keep the dated event separate from the article. Tomorrow's feed may
    // have replaced the only explanation of why this page appeared.
    if turn.outcome["kind"] == "read" {
        if let Some(lead) = scene["today"]["pages"].as_array().and_then(|pages| {
            pages
                .iter()
                .find(|p| p["page"] == turn.outcome["page"] && p["event"].is_string())
        }) {
            turn.outcome["on_this_day"] = json!({"source":scene["today"]["source"],
                "year":lead["year"], "event":lead["event"]});
        }
    }
    Ok(minutes)
}

/// A page the process chose to watch can wake it before its next alarm.
/// A model response cannot directly start a new turn.
pub async fn tick(
    history: &Journal,
    world: &World,
    models: &Models,
    now: i64,
) -> Result<Option<Turn>> {
    let mut update = None;
    if world.online() && now < history.due()? {
        if let Some((step, page, previous)) = history.reserve_check(now)? {
            let prior = history.entry(step)?.ok_or("missing watched read")?;
            let section = prior["outcome"]["section"].as_str();
            match world.read(page, section).await {
                Ok(article) if article["revision"].as_u64().is_some_and(|r| r > previous) => {
                    // An edit elsewhere on the page may leave all the text
                    // available to this process unchanged.
                    let changed = prior["outcome"]["excerpt"] != article["excerpt"];
                    update = Some(json!({"step":step,"previous":previous,
                        "excerpt_changed":changed,"article":article}));
                }
                Ok(_) => return Ok(None),
                Err(e) => {
                    eprintln!("AgentYou: no revision confirmed ({e}), keeping the alarm");
                    return Ok(None);
                }
            }
        }
    }
    let Some(mut turn) = history.claim(now, models.name(), update)? else {
        return Ok(None);
    };
    let minutes = match decide(history, &mut turn, world, models).await {
        Ok(m) => m,
        Err(e) => {
            turn.outcome = json!({"kind":"failed","error":e.to_string()});
            // A failed action may delay a wake, never bring it forward.
            turn.plan.as_ref().map_or(60, |plan| plan.minutes.max(60))
        }
    };
    history.finish(&mut turn, minutes)?;
    Ok(Some(turn))
}

#[cfg(test)]
mod tests;
