//! Outbound observations only. The model supplies a search string or a
//! previously seen title, never a URL, headers or executable code.
use crate::Result;
use reqwest::{Client, RequestBuilder};
use serde_json::{json, Value};
use std::{collections::BTreeMap, time::Duration};

pub struct World {
    client: Option<Client>,
    base: String,
}

pub(crate) async fn receive(request: RequestBuilder, limit: usize) -> Result<Value> {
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
            return Err("response too large".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| "invalid JSON response".into())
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
    pub(crate) async fn read(&self, page: u64) -> Result<Value> {
        let request = self.get("/w/api.php")?.query(&[
            ("action", "query"),
            ("format", "json"),
            ("formatversion", "2"),
            ("prop", "extracts|info"),
            ("exintro", "1"),
            ("exchars", "960"),
            ("explaintext", "1"),
            ("pageids", &page.to_string()),
        ]);
        let response = receive(request, 256_000).await?;
        let p = &response["query"]["pages"][0];
        if p["pageid"] != page || p["ns"] != 0 {
            return Err("page not available".into());
        }
        let revision = p["lastrevid"]
            .as_u64()
            .filter(|r| *r > 0)
            .ok_or("missing revision")?;
        let extract = p["extract"]
            .as_str()
            .filter(|t| !t.trim().is_empty())
            .ok_or("empty introduction")?;
        Ok(
            json!({"kind":"read","page":page,"title":short(p["title"].as_str().ok_or("missing title")?,120),
            "revision":revision, "source":format!("{}/w/index.php?oldid={revision}",self.base),"excerpt":short(extract,960)}),
        )
    }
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

// A model chooses a visible title. Only the host resolves a numeric page id.
// Distinct ids can share a truncated title. Omit such a title entirely.
pub(crate) fn read_options(scene: &Value) -> BTreeMap<String, u64> {
    let mut options = BTreeMap::new();
    for source in [
        &scene["today"],
        &scene["update"]["article"],
        &scene["last"]["update"]["article"],
        &scene["recalled"]["update"]["article"],
        &scene["last"]["result"],
        &scene["recalled"]["result"],
        &scene["earlier_read"]["result"],
    ] {
        for item in std::iter::once(source).chain(source["pages"].as_array().into_iter().flatten())
        {
            if let (Some(title), Some(id)) = (item["title"].as_str(), item["page"].as_u64()) {
                let entry = options.entry(title.to_owned()).or_insert(id);
                if *entry != id {
                    *entry = 0;
                }
            }
        }
    }
    options.retain(|_, id| *id != 0);
    options
}
