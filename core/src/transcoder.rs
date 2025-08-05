use std::process::{Command, Stdio};

pub fn transcode(input_url: &str, output_url: &str) -> Result<String, String> {
    let ffmpeg_check = Command::new("ffmpeg").arg("-version").output();
    if let Err(e) = ffmpeg_check {
        return Err(format!("ffmpeg tidak ditemukan di PATH: {}", e));
    }
    let output = Command::new("ffmpeg")
        .arg("-y")
        .arg("-i")
        .arg(input_url)
        .arg("-c")
        .arg("copy")
        .arg(output_url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Gagal menjalankan ffmpeg: {}", e))?;

    if output.status.success() {
        Ok(format!("Transcoding berhasil: {} -> {}", input_url, output_url))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("Transcoding gagal:\n{}", stderr))
    }
}
