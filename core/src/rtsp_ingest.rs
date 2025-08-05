use reqwest::blocking::get;

pub fn ingest_hls(url: &str) -> Result<String, String> {
    let response = get(url).map_err(|e| format!("Gagal mengakses {}: {}", url, e))?;
    if !response.status().is_success() {
        return Err(format!("HTTP error ({}): {}", response.status(), url));
    }
    let content = response.text().map_err(|e| format!("Gagal membaca response: {}", e))?;
    Ok(content)
}

pub fn ingest_rtsp(url: &str) -> Result<String, String> {
    Ok(format!("(Simulasi) RTSP ingest dari: {}", url))
}
