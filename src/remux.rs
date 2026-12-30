use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;
use std::process::Command;

fn build_remux_cmd(path: &Path, keep_audio_indices: &[u32], tmp_path: &Path) -> Command {
    let mut cmd = Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-v",
        "error",
        "-i",
        &path.display().to_string(),
        "-map",
        "0:v",
    ]);
    for &idx in keep_audio_indices {
        cmd.args(["-map", &format!("0:{idx}")]);
    }
    cmd.args([
        "-map",
        "0:s?",
        "-map_chapters",
        "0",
        "-c",
        "copy",
        &tmp_path.display().to_string(),
    ]);
    cmd
}

/// Executes a zero-loss stream-copy remux, keeping only specified audio stream indices.
/// Writes to a temporary file, verifies integrity, and atomically replaces the original.
pub fn remux_lossless(path: &Path, keep_audio_indices: &[u32]) -> Result<u64> {
    if keep_audio_indices.is_empty() {
        bail!("Safety violation: cannot remux with zero audio streams.");
    }
    let orig_size = fs::metadata(path)
        .with_context(|| format!("Failed to read metadata for {}", path.display()))?
        .len();
    let tmp_path = path.with_extension("dubstrip.tmp.mkv");
    if tmp_path.exists() {
        let _ = fs::remove_file(&tmp_path);
    }
    let output = build_remux_cmd(path, keep_audio_indices, &tmp_path)
        .output()
        .with_context(|| format!("Failed to run ffmpeg remux for {}", path.display()))?;
    if !output.status.success() {
        let _ = fs::remove_file(&tmp_path);
        bail!(
            "ffmpeg remux failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let new_size = fs::metadata(&tmp_path)
        .with_context(|| "Failed to read remuxed temporary file metadata")?
        .len();
    if new_size < 10 * 1024 {
        let _ = fs::remove_file(&tmp_path);
        bail!("Remuxed file is suspiciously small ({new_size} bytes). Aborting swap.");
    }
    fs::rename(&tmp_path, path).with_context(|| {
        format!(
            "Failed to replace original file with {}",
            tmp_path.display()
        )
    })?;
    Ok(orig_size.saturating_sub(new_size))
}

#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;

    if bytes >= GIB {
        format!("{}.{:02} GiB", bytes / GIB, ((bytes % GIB) * 100) / GIB)
    } else if bytes >= MIB {
        format!("{}.{} MiB", bytes / MIB, ((bytes % MIB) * 10) / MIB)
    } else if bytes >= KIB {
        format!("{}.{} KiB", bytes / KIB, ((bytes % KIB) * 10) / KIB)
    } else {
        format!("{bytes} B")
    }
}
