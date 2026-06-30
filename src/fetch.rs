// File: src\fetch.rs
// Author: Hadi Cahyadi <cumulus13@gmail.com>
// Date: 2026-06-25
// Description: 
// License: MIT

const BASE_URL: &str = "https://www.toptal.com/developers/gitignore/api";

pub fn fetch_template(name: &str) -> anyhow::Result<String> {
    let url = format!("{}/{}", BASE_URL, name.to_lowercase());
    let resp = minreq::get(&url)
        .with_timeout(15)
        .send()?;
    if resp.status_code != 200 {
        anyhow::bail!("Template '{}' not found (HTTP {})", name, resp.status_code);
    }
    let body = resp.as_str()?.to_string();
    if body.trim().is_empty() {
        anyhow::bail!("Template '{}' returned empty content", name);
    }
    Ok(body)
}

pub fn fetch_list() -> anyhow::Result<Vec<String>> {
    let url = "https://www.toptal.com/developers/gitignore/api/list?format=json";
    let resp = minreq::get(url).with_timeout(15).send()?;
    let body = resp.as_str()?;
    // Try JSON object
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(arr) = v.get("templates").and_then(|t| t.as_array()) {
            return Ok(arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect());
        }
        if let Some(obj) = v.as_object() {
            let mut names: Vec<String> = obj.keys().cloned().collect();
            names.sort();
            return Ok(names);
        }
    }
    // Fallback: comma/newline separated
    let list = body.split([',', '\n'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    Ok(list)
}
