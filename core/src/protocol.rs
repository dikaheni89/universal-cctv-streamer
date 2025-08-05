#[derive(Debug)]
pub enum StreamProtocol {
    Hls,
    Rtsp,
    Dash,
    Unknown,
}

pub fn detect_protocol(url: &str) -> StreamProtocol {
    if url.starts_with("rtsp://") {
        StreamProtocol::Rtsp
    } else if url.ends_with(".m3u8") {
        StreamProtocol::Hls
    } else if url.ends_with(".mpd") {
        StreamProtocol::Dash
    } else {
        StreamProtocol::Unknown
    }
}
