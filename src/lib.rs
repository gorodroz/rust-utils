use pyo3::prelude::*;
use ffmpeg_next as ffmpeg;
use std::path::Path;

#[pyfunction]
fn fast_merge(video_path: String, audio_path: String, output_path: String) -> PyResult<()> {
    ffmpeg::init().map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

    if Path::new(&output_path).exists() {
        std::fs::remove_file(&output_path)
            .map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    }

    // Running ffmpeg as if inside Rust (similar to the command line)
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-y",
            "-i", &video_path,
            "-i", &audio_path,
            "-map", "0:v:0",
            "-map", "1:a:0",
            "-c:v", "copy",
            "-c:a", "aac",
            &output_path,
        ])
        .status()
        .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;

    if !status.success() {
        return Err(pyo3::exceptions::PyRuntimeError::new_err("FFmpeg failed"));
    }

    Ok(())
}

#[pymodule]
fn rust_utils(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(fast_merge, m)?)?;
    Ok(())
}