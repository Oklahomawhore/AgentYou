//! Outbound observations only. The model supplies a search string or a
//! previously seen title, never a URL, headers or executable code.
use crate::Result;
use reqwest::{Client, RequestBuilder};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    time::Duration,
};

pub struct World {
    client: Option<Client>,
    base: String,
}

pub(crate) async fn receive(request: RequestBuilder, limit: usize) -> Result<Value> {
    bounded_json(request, limit)
        .await?
        .ok_or_else(|| "response too large".into())
}

async fn bounded_json(request: RequestBuilder, limit: usize) -> Result<Option<Value>> {
    let mut response = request.send().await.map_err(|e| {
        if e.is_timeout() {
            "request timed out"
        } else {
            "connection failed"
        }
    })?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status().as_u16()).into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "incomplete response")? {
        if bytes.len() + chunk.len() > limit {
            return Ok(None);
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| "invalid JSON response".into())
}

pub(crate) fn client() -> reqwest::ClientBuilder {
    Client::builder()
        .user_agent(concat!(
            "AgentYou/",
            env!("CARGO_PKG_VERSION"),
            " (https://github.com/Oklahomawhore/AgentYou)"
        ))
        .connect_timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
}

impl World {
    pub fn new(online: bool) -> Result<Self> {
        Ok(Self {
            client: if online {
                Some(client().timeout(Duration::from_secs(30)).build()?)
            } else {
                None
            },
            base: "https://en.wikipedia.org".into(),
        })
    }
    #[cfg(test)]
    pub(crate) fn fixture(port: u16) -> Self {
        Self {
            client: Some(
                client()
                    .no_proxy()
                    .timeout(Duration::from_secs(4))
                    .build()
                    .unwrap(),
            ),
            base: format!("http://127.0.0.1:{port}"),
        }
    }

    pub fn online(&self) -> bool {
        self.client.is_some()
    }
    fn get(&self, path: &str) -> Result<RequestBuilder> {
        Ok(self
            .client
            .as_ref()
            .ok_or("web disabled")?
            .get(format!("{}{path}", self.base)))
    }
    pub(crate) async fn today(&self, date: &str) -> Result<Value> {
        let day = date.get(..10).ok_or("invalid date")?.replace('-', "/");
        let path = format!("/api/rest_v1/feed/featured/{day}");
        let response = receive(self.get(&path)?, 2_000_000).await?;
        let mut pages = Vec::new();
        let mut add = |section: &str, p: &Value, year: Option<i64>, event: Option<&str>| {
            if let (Some(id), Some(title)) = (p["pageid"].as_u64(), p["title"].as_str()) {
                let mut page = json!({"section":section,"page":id,"title":short(title,120).replace('_'," "),"year":year});
                // This label describes the linked page. A dated event may
                // concern only one part of the page's subject.
                if let Some(label) = p["description"]
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    page["description"] = json!(short(label, 160));
                }
                if let Some(event) = event {
                    page["event"] = json!(short(event, 280));
                }
                pages.push(page);
            }
        };
        add("featured", &response["tfa"], None, None);
        for item in response["news"].as_array().into_iter().flatten().take(3) {
            add("news link", &item["links"][0], None, None);
        }
        for item in response["onthisday"]
            .as_array()
            .into_iter()
            .flatten()
            .take(2)
        {
            add(
                "on this day",
                &item["pages"][0],
                item["year"].as_i64(),
                item["text"].as_str(),
            );
        }
        if pages.is_empty() {
            return Err("no featured pages".into());
        }
        Ok(json!({"source":format!("{}{path}",self.base),"pages":pages}))
    }
    pub(crate) async fn search(&self, query: &str) -> Result<Value> {
        let request = self
            .get("/w/rest.php/v1/search/page")?
            .query(&[("q", query), ("limit", "4")]);
        let response = receive(request, 256_000).await?;
        search_results(&response)
    }
    pub(crate) async fn read(&self, page: u64, section: Option<&str>) -> Result<Value> {
        let request = || -> Result<RequestBuilder> {
            Ok(self.get("/w/api.php")?.query(&[
                ("action", "query"),
                ("format", "json"),
                ("formatversion", "2"),
                ("prop", "extracts|info"),
                ("explaintext", "1"),
                ("exsectionformat", "wiki"),
                ("pageids", &page.to_string()),
            ]))
        };
        // Send only the page ID to Wikipedia. Keep the bounded intro
        // available on articles too large to inspect for sections.
        let (response, full) = match bounded_json(request()?, 256_000).await? {
            Some(data) => (data, true),
            None if section.is_none() => (
                receive(
                    request()?.query(&[("exintro", "1"), ("exchars", "960")]),
                    256_000,
                )
                .await?,
                false,
            ),
            None => return Err("article too large to read that section".into()),
        };
        let p = &response["query"]["pages"][0];
        if p["pageid"] != page || p["ns"] != 0 {
            return Err("page not available".into());
        }
        let revision = p["lastrevid"]
            .as_u64()
            .filter(|r| *r > 0)
            .ok_or("missing revision")?;
        let (intro, sections) = article_parts(p["extract"].as_str().ok_or("missing article text")?);
        let mut result = json!({"kind":"read","page":page,"title":short(p["title"].as_str().ok_or("missing title")?,120),
            "revision":revision,"source":format!("{}/w/index.php?oldid={revision}",self.base)});
        let (text, limit) = if let Some(name) = section {
            let (_, body) = sections
                .iter()
                .find(|(k, _)| *k == name)
                .ok_or("section missing or ambiguous in this revision")?;
            result["section"] = json!(name);
            (*body, 8_000)
        } else {
            if intro.is_empty() {
                return Err("empty introduction".into());
            }
            (intro, if full { 4_000 } else { 960 })
        };
        let mut excerpt = short(text, limit);
        // The fallback response may have been shortened by Wikipedia.
        if !full || excerpt.len() < text.len() {
            result["limited"] = json!(true);
        }
        // Cut back at most 80 characters to avoid ending inside a word.
        if excerpt.len() < text.len() && !text[excerpt.len()..].starts_with(char::is_whitespace) {
            if let Some((i, _)) = excerpt
                .char_indices()
                .rev()
                .take(80)
                .find(|(_, c)| c.is_whitespace())
            {
                excerpt.truncate(i);
            }
        }
        result["excerpt"] = Value::String(excerpt);
        if !sections.is_empty() {
            result["sections"] = json!(sections.iter().take(12).map(|s| s.0).collect::<Vec<_>>());
        }
        Ok(result)
    }
}

// The TextExtracts "wiki" format puts the heading level in matching runs
// of '='. A heading identifies one passage only while it stays unambiguous.
fn article_parts(text: &str) -> (&str, Vec<(&str, &str)>) {
    // A page beginning at a heading has no introductory passage.
    let mut chunks = text.strip_prefix("==").unwrap_or(text).split("\n==");
    let intro = if text.starts_with("==") {
        ""
    } else {
        chunks.next().unwrap_or_default().trim()
    };
    let mut seen = HashSet::new();
    let mut duplicates = HashSet::new();
    let mut sections = Vec::new();
    for part in chunks {
        let (line, body) = part.split_once('\n').unwrap_or((part, ""));
        let suffix = line.trim_start_matches('=');
        let depth = 2 + (line.len() - suffix.len());
        let name = suffix.trim_end_matches('=');
        let heading = name.trim();
        if depth > 6 || suffix.len() - name.len() != depth || !crate::bounded(heading, 120) {
            continue;
        }
        if !seen.insert(heading) {
            duplicates.insert(heading);
        }
        if !body.trim().is_empty() {
            sections.push((heading, body.trim()));
        }
    }
    sections.retain(|(name, _)| !duplicates.contains(name));
    (intro, sections)
}

fn short(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

fn search_results(response: &Value) -> Result<Value> {
    let mut pages = Vec::new();
    for item in response["pages"]
        .as_array()
        .ok_or("missing search results")?
        .iter()
        .take(4)
    {
        let id = item["id"]
            .as_u64()
            .filter(|i| *i > 0)
            .ok_or("missing page id")?;
        let text = item["excerpt"]
            .as_str()
            .unwrap_or("")
            .replace("<span class=\"searchmatch\">", "")
            .replace("</span>", "");
        pages.push(
            json!({"page":id,"title":short(item["title"].as_str().ok_or("missing title")?,120),
            "source":format!("https://en.wikipedia.org/?curid={id}"),"snippet":short(&text,180)}),
        );
    }
    let kind = if pages.is_empty() {
        "no_matches"
    } else {
        "found"
    };
    Ok(json!({"kind":kind,"pages":pages}))
}

pub(crate) struct Page {
    pub id: u64,
    pub sections: Vec<String>,
}

// One map drives both the offered actions and the host's checks. Never
// resolve a truncated title shared by different page IDs.
pub(crate) fn read_options(scene: &Value, listings: &[Value]) -> BTreeMap<String, Page> {
    let mut options = BTreeMap::new();
    let mut latest = BTreeMap::new();
    for source in [
        &scene["today"],
        &scene["update"]["article"],
        &scene["while_paused"]["article"],
        &scene["last"]["update"]["article"],
        &scene["before_pause"]["update"]["article"],
        &scene["recalled"]["update"]["article"],
        &scene["last"]["result"],
        &scene["before_pause"]["result"],
        &scene["recalled"]["result"],
        &scene["recalled"]["sights"],
        &scene["earlier_read"]["result"],
    ]
    .into_iter()
    .chain(listings)
    {
        for item in std::iter::once(source).chain(source["pages"].as_array().into_iter().flatten())
        {
            let (Some(title), Some(id)) = (item["title"].as_str(), item["page"].as_u64()) else {
                continue;
            };
            let page = options.entry(title.to_owned()).or_insert_with(|| Page {
                id,
                sections: vec![],
            });
            if page.id != id {
                page.id = 0;
            }
            // A recalled article can precede a newer read in this list.
            // Follow the page ID across renames, even if no headings remain.
            let known = latest.entry(id).or_insert(item);
            if item["revision"].as_u64() > known["revision"].as_u64() {
                *known = item;
            }
        }
    }
    options.retain(|_, page| page.id != 0);
    for page in options.values_mut() {
        if let Some(names) = latest[&page.id]["sections"].as_array() {
            page.sections = names
                .iter()
                .filter_map(Value::as_str)
                .take(12)
                .map(str::to_owned)
                .collect();
        }
    }
    options
}
