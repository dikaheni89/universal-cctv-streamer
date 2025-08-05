use reqwest::blocking::get;

// DASH (.mpd, XML, dummy)
pub fn ingest_dash(url: &str) -> Result<String, String> {
    let response = get(url).map_err(|e| format!("Request error: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("HTTP error: {}", response.status()));
    }
    let content = response.text().map_err(|e| format!("Read error: {}", e))?;
    Ok(content)
}
