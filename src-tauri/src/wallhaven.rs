use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SEARCH_URL: &str = "https://wallhaven.cc/api/v1/search";
const ITEM_URL: &str = "https://wallhaven.cc/api/v1/w";
const CACHE_TTL: Duration = Duration::from_secs(600);
const MIN_REQ_INTERVAL: Duration = Duration::from_millis(1300);
const FREE_LIMIT_PER_MIN: usize = 30;
const KEYED_LIMIT_PER_MIN: usize = 45;
const MAX_CACHE_ENTRIES: usize = 24;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallhavenThumbs {
    pub large: String,
    pub original: String,
    pub small: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all(deserialize = "snake_case", serialize = "camelCase"))]
pub struct WallhavenItem {
    pub id: String,
    pub url: String,
    #[serde(alias = "dimension_x")]
    pub width: u32,
    #[serde(alias = "dimension_y")]
    pub height: u32,
    pub resolution: String,
    pub path: String,
    pub colors: Vec<String>,
    pub thumbs: WallhavenThumbs,
    pub category: String,
    pub purity: String,
    pub favorites: u32,
    pub file_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallhavenPage {
    pub items: Vec<WallhavenItem>,
    pub current_page: u32,
    pub last_page: u32,
    pub total: u64,
    pub rate_limit_remaining: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedWallhavenPage {
    pub fetched_at: u64,
    pub query_url: String,
    pub page: WallhavenPage,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallhavenSearchArgs {
    pub page: Option<u32>,
    pub range: Option<String>,
    pub query: Option<String>,
    pub colors: Option<Vec<String>>,
    pub resolution: Option<String>,
    pub purity: Option<String>,
    pub prefetch: Option<bool>,
}

#[derive(Deserialize)]
struct SearchResponse {
    data: Vec<WallhavenItem>,
    meta: SearchMeta,
}

#[derive(Deserialize)]
struct SearchMeta {
    current_page: u32,
    last_page: u32,
    total: u64,
}

#[derive(Deserialize)]
struct ItemResponse {
    data: WallhavenItem,
}

pub struct WallhavenClient {
    http: reqwest::blocking::Client,
    cache: Mutex<HashMap<String, (Instant, WallhavenPage)>>,
    item_cache: Mutex<HashMap<String, (Instant, WallhavenItem)>>,
    last_request: Mutex<Option<Instant>>,
    per_minute: Mutex<Vec<Instant>>,
}

impl Default for WallhavenClient {
    fn default() -> Self {
        Self {
            http: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(30))
                .user_agent("HyperWin/0.1 theme-switcher")
                .build()
                .expect("failed to build HTTP client"),
            cache: Mutex::new(HashMap::new()),
            item_cache: Mutex::new(HashMap::new()),
            last_request: Mutex::new(None),
            per_minute: Mutex::new(Vec::new()),
        }
    }
}

impl WallhavenClient {
    pub fn search(
        &self,
        args: &WallhavenSearchArgs,
        api_key: &str,
        persist: bool,
    ) -> Result<WallhavenPage, String> {
        let url = build_search_url(args, api_key);

        if let Some((at, page)) = self.cache.lock().unwrap().get(&url) {
            if at.elapsed() < CACHE_TTL {
                return Ok(page.clone());
            }
        }

        let limit = if api_key.trim().is_empty() {
            FREE_LIMIT_PER_MIN
        } else {
            KEYED_LIMIT_PER_MIN
        };
        let (json, remaining) = self.get_json(&url, limit)?;
        let resp: SearchResponse = serde_json::from_value(json)
            .map_err(|e| format!("failed to parse Wallhaven response: {e}"))?;
        let page = WallhavenPage {
            items: resp.data,
            current_page: resp.meta.current_page,
            last_page: resp.meta.last_page,
            total: resp.meta.total,
            rate_limit_remaining: remaining,
        };
        self.cache
            .lock()
            .unwrap()
            .insert(url.clone(), (Instant::now(), page.clone()));
        self.evict_if_needed();
        if persist {
            persist_last(&url, &page);
        }
        Ok(page)
    }

    pub fn get_by_id(&self, id: &str) -> Result<WallhavenItem, String> {
        if let Some((at, item)) = self.item_cache.lock().unwrap().get(id) {
            if at.elapsed() < CACHE_TTL {
                return Ok(item.clone());
            }
        }
        let url = format!("{ITEM_URL}/{id}");
        let (json, _) = self.get_json(&url, KEYED_LIMIT_PER_MIN)?;
        let resp: ItemResponse = serde_json::from_value(json)
            .map_err(|e| format!("failed to parse Wallhaven item: {e}"))?;
        self.item_cache
            .lock()
            .unwrap()
            .insert(id.to_string(), (Instant::now(), resp.data.clone()));
        Ok(resp.data)
    }

    pub fn cached(&self) -> Option<CachedWallhavenPage> {
        let raw = std::fs::read_to_string(crate::paths::wallhaven_cache_file()).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn download(&self, url: &str, save_path: Option<&str>) -> Result<String, String> {
        let target = match save_path {
            Some(p) if !p.trim().is_empty() => PathBuf::from(p),
            _ => {
                let name = url
                    .rsplit('/')
                    .next()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("wallhaven.jpg");
                crate::paths::wallhaven_dir().join(name)
            }
        };

        if target.exists() {
            if let Ok(m) = target.metadata() {
                if m.len() > 0 {
                    return Ok(target.to_string_lossy().into_owned());
                }
            }
        }

        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let mut resp = self
            .http
            .get(url)
            .header("Referer", "https://wallhaven.cc/")
            .timeout(Duration::from_secs(120))
            .send()
            .map_err(|e| map_http_err(&e))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(format!("download failed: HTTP {}", status.as_u16()));
        }

        let mut f = std::fs::File::create(&target)
            .map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        std::io::copy(&mut resp, &mut f).map_err(|e| format!("download interrupted: {e}"))?;
        Ok(target.to_string_lossy().into_owned())
    }

    fn get_json(&self, url: &str, max_per_min: usize) -> Result<(serde_json::Value, Option<u32>), String> {
        self.throttle(max_per_min)?;
        let resp = self
            .http
            .get(url)
            .header("Referer", "https://wallhaven.cc/")
            .send()
            .map_err(|e| map_http_err(&e))?;
        let remaining = resp
            .headers()
            .get("X-RateLimit-Remaining")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u32>().ok());
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().unwrap_or_default();
            return Err(format!("Wallhaven API error {}: {}", status.as_u16(), body));
        }
        let json: serde_json::Value = resp
            .json()
            .map_err(|e| format!("invalid JSON from Wallhaven: {e}"))?;
        Ok((json, remaining))
    }

    fn throttle(&self, max_per_min: usize) -> Result<(), String> {
        let now = Instant::now();
        if let Some(last) = self.last_request.lock().unwrap().as_ref() {
            let elapsed = now.duration_since(*last);
            if elapsed < MIN_REQ_INTERVAL {
                std::thread::sleep(MIN_REQ_INTERVAL - elapsed);
            }
        }
        let mut window = self.per_minute.lock().unwrap();
        window.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        if window.len() >= max_per_min {
            return Err(format!(
                "Wallhaven rate limit reached ({max_per_min} req/min). Try again shortly."
            ));
        }
        let now = Instant::now();
        window.push(now);
        *self.last_request.lock().unwrap() = Some(now);
        Ok(())
    }

    fn evict_if_needed(&self) {
        let mut cache = self.cache.lock().unwrap();
        if cache.len() <= MAX_CACHE_ENTRIES {
            return;
        }
        let mut entries: Vec<(Instant, String)> = cache
            .iter()
            .map(|(k, v)| (v.0, k.clone()))
            .collect();
        entries.sort_by_key(|(t, _)| *t);
        let overflow = cache.len() - MAX_CACHE_ENTRIES;
        for (_, key) in entries.into_iter().take(overflow) {
            cache.remove(&key);
        }
    }
}

fn build_search_url(args: &WallhavenSearchArgs, api_key: &str) -> String {
    let api_key = api_key.trim();
    let purity = if api_key.is_empty() || args.purity.as_deref() == Some("100") {
        "100"
    } else {
        args.purity.as_deref().unwrap_or("100")
    };

    let mut parts = vec![
        "sorting=toplist".to_string(),
        format!("topRange={}", encode(args.range.as_deref().unwrap_or("1M"))),
        format!("purity={}", encode(purity)),
        "categories=100".to_string(),
        "ratios=16x9".to_string(),
        format!("page={}", args.page.unwrap_or(1).max(1)),
    ];

    if let Some(q) = args.query.as_deref() {
        let q = q.trim();
        if !q.is_empty() {
            parts.push(format!("q={}", encode(q)));
        }
    }
    if let Some(r) = args.resolution.as_deref() {
        if !r.is_empty() {
            parts.push(format!("resolutions={}", encode(r)));
        }
    }
    if let Some(cols) = &args.colors {
        let cleaned: Vec<String> = cols
            .iter()
            .filter_map(|c| {
                let s = c.trim().trim_start_matches('#');
                if s.len() == 6 && s.chars().all(|ch| ch.is_ascii_hexdigit()) {
                    Some(s.to_ascii_uppercase())
                } else {
                    None
                }
            })
            .collect();
        if !cleaned.is_empty() {
            parts.push(format!("colors={}", cleaned.join(",")));
        }
    }
    if !api_key.is_empty() {
        parts.push(format!("apikey={}", encode(api_key)));
    }

    format!("{SEARCH_URL}?{}", parts.join("&"))
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn map_http_err(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "Request to Wallhaven timed out.".into()
    } else if e.is_connect() || e.is_builder() {
        "Could not reach wallhaven.cc — check your internet connection.".into()
    } else {
        format!("Wallhaven request failed: {e}")
    }
}

fn persist_last(url: &str, page: &WallhavenPage) {
    let data = CachedWallhavenPage {
        fetched_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        query_url: url.to_string(),
        page: page.clone(),
    };
    if let Ok(json) = serde_json::to_string(&data) {
        let _ = std::fs::write(crate::paths::wallhaven_cache_file(), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_ITEM: &str = r#"{
        "id": "abcdef",
        "url": "https://wallhaven.cc/w/abcdef",
        "dimension_x": 3840,
        "dimension_y": 2160,
        "resolution": "3840x2160",
        "path": "https://w.wallhaven.cc/full/ab/wallhaven-abcdef.jpg",
        "colors": ["4b5048", "9c9c8c", "e6e4e1"],
        "thumbs": {
            "large": "https://w.wallhaven.cc/small/ab/th-abcdef.jpg",
            "original": "https://w.wallhaven.cc/small/ab/th-abcdef.jpg",
            "small": "https://w.wallhaven.cc/small/ab/th-abcdef.jpg"
        },
        "category": "general",
        "purity": "sfw",
        "favorites": 123,
        "file_size": 2048576
    }"#;

    #[test]
    fn parses_search_item_with_dimension_fields() {
        let item: WallhavenItem = serde_json::from_str(SAMPLE_ITEM).expect("should parse");
        assert_eq!(item.width, 3840);
        assert_eq!(item.height, 2160);
        assert_eq!(item.file_size, 2048576);
    }

    #[test]
    fn round_trips_camel_case() {
        let item: WallhavenItem = serde_json::from_str(SAMPLE_ITEM).unwrap();
        let json = serde_json::to_string(&item).unwrap();
        assert!(json.contains("\"width\":3840"));
        assert!(json.contains("\"height\":2160"));
    }
}
