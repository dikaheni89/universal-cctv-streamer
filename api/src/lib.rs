pub use core::{detect_protocol, StreamProtocol, ingest_hls, ingest_rtsp, ingest_dash};

pub fn ingest_stream(url: &str) -> Result<String, String> {
    match detect_protocol(url) {
        StreamProtocol::Hls => ingest_hls(url),
        StreamProtocol::Rtsp => ingest_rtsp(url),
        StreamProtocol::Dash => ingest_dash(url),
        StreamProtocol::Unknown => Err("Unknown or unsupported stream protocol".to_string()),
    }
}

pub use core::get_system_resource;
pub use core::{load_config, AppConfig};
