use crate::probe::{probe_file, MediaInfo};
use anyhow::{bail, Context, Result};
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MIN_REMUX_BYTES: u64 = 10 * 1024;
const MIN_DURATION_TOLERANCE_SECS: f64 = 2.0;
const DURATION_TOLERANCE_RATIO: f64 = 0.01;
const MAX_TEMP_ATTEMPTS: u32 = 32;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempFileGuard {
    path: PathBuf,
    active: bool,
}

impl TempFileGuard {
    fn disarm(&mut self) {
        self.active = false;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn parent_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

fn build_temp_name(path: &Path, seq: u64) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("media");
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) if !ext.is_empty() => format!(".{stem}.dubstrip.{pid}.{nanos}.{seq}.tmp.{ext}"),
        _ => format!(".{stem}.dubstrip.{pid}.{nanos}.{seq}.tmp"),
    }
}

fn create_sibling_temp_file(path: &Path) -> Result<TempFileGuard> {
    let dir = parent_dir(path);
    for _ in 0..MAX_TEMP_ATTEMPTS {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = dir.join(build_temp_name(path, seq));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(_file) => {
                return Ok(TempFileGuard {
                    path: candidate,
                    active: true,
                });
            }
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(err).with_context(|| {
                    format!("Failed to create temporary file in {}", dir.display())
                });
            }
        }
    }
    bail!(
        "Failed to allocate a unique temporary file alongside {}",
        path.display()
    );
}

fn verify_remux(before: &MediaInfo, after: &MediaInfo, keep_audio_indices: &[u32]) -> Result<()> {
    if after.size_bytes < MIN_REMUX_BYTES {
        bail!(
            "Remuxed file is suspiciously small ({} bytes). Preserving original.",
            after.size_bytes
        );
    }
    if after.video_count != before.video_count {
        bail!(
            "Video stream count mismatch (expected {}, got {}). Preserving original.",
            before.video_count,
            after.video_count
        );
    }
    if after.audio_streams.len() != keep_audio_indices.len() {
        bail!(
            "Audio stream count mismatch (expected {}, got {}). Preserving original.",
            keep_audio_indices.len(),
            after.audio_streams.len()
        );
    }
    if after.subtitle_count != before.subtitle_count {
        bail!(
            "Subtitle stream count mismatch (expected {}, got {}). Preserving original.",
            before.subtitle_count,
            after.subtitle_count
        );
    }
    if let Some(orig_dur) = before.duration_secs {
        let Some(new_dur) = after.duration_secs else {
            bail!("Remuxed file is missing duration metadata. Preserving original.");
        };
        let tolerance = (orig_dur * DURATION_TOLERANCE_RATIO).max(MIN_DURATION_TOLERANCE_SECS);
        if (new_dur - orig_dur).abs() > tolerance {
            bail!(
                "Duration mismatch (expected {orig_dur:.2}s, got {new_dur:.2}s, tolerance {tolerance:.2}s). Preserving original."
            );
        }
    }
    Ok(())
}

fn sync_and_replace(tmp: &mut TempFileGuard, dest: &Path) -> Result<()> {
    OpenOptions::new()
        .write(true)
        .open(&tmp.path)
        .and_then(|f| f.sync_all())
        .with_context(|| format!("Failed to flush remuxed file {}", tmp.path.display()))?;
    fs::rename(&tmp.path, dest).with_context(|| {
        format!(
            "Failed to replace original file with {}",
            tmp.path.display()
        )
    })?;
    tmp.disarm();
    if let Ok(dir) = File::open(parent_dir(dest)) {
        let _ = dir.sync_all();
    }
    Ok(())
}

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
/// Writes to an isolated sibling temp file, verifies streams and duration, then atomically replaces the original.
pub fn remux_lossless(path: &Path, keep_audio_indices: &[u32]) -> Result<u64> {
    if keep_audio_indices.is_empty() {
        bail!("Safety violation: cannot remux with zero audio streams.");
    }
    let before = probe_file(path)
        .with_context(|| format!("Failed to probe original file {}", path.display()))?;
    let mut tmp = create_sibling_temp_file(path)?;
    let output = build_remux_cmd(path, keep_audio_indices, &tmp.path)
        .output()
        .with_context(|| format!("Failed to run ffmpeg remux for {}", path.display()))?;
    if !output.status.success() {
        bail!(
            "ffmpeg remux failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let after =
        probe_file(&tmp.path).context("Failed to probe remuxed output. Preserving original.")?;
    verify_remux(&before, &after, keep_audio_indices)?;
    sync_and_replace(&mut tmp, path)?;
    Ok(before.size_bytes.saturating_sub(after.size_bytes))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::AudioStream;

    fn sample_audio(index: u32) -> AudioStream {
        AudioStream {
            index,
            codec: "aac".to_string(),
            channels: 2,
            language: "jpn".to_string(),
            title: String::new(),
            is_default: true,
            is_original: true,
        }
    }

    fn sample_media(
        size_bytes: u64,
        duration_secs: Option<f64>,
        streams: (usize, usize, usize),
    ) -> MediaInfo {
        let (video_count, audio_count, subtitle_count) = streams;
        MediaInfo {
            path: PathBuf::from("movie.mkv"),
            size_bytes,
            duration_secs,
            video_count,
            audio_streams: (1..=audio_count).map(|i| sample_audio(i as u32)).collect(),
            subtitle_count,
        }
    }

    #[test]
    fn verify_accepts_matching_streams_and_duration() {
        let before = sample_media(200_000, Some(600.0), (1, 2, 1));
        let after = sample_media(120_000, Some(598.5), (1, 1, 1));
        assert!(verify_remux(&before, &after, &[1]).is_ok());
    }

    #[test]
    fn verify_rejects_stream_and_duration_regressions() {
        let before = sample_media(200_000, Some(100.0), (1, 2, 1));
        assert!(verify_remux(&before, &sample_media(500, Some(100.0), (1, 1, 1)), &[1]).is_err());
        assert!(verify_remux(
            &before,
            &sample_media(100_000, Some(100.0), (0, 1, 1)),
            &[1]
        )
        .is_err());
        assert!(verify_remux(
            &before,
            &sample_media(100_000, Some(100.0), (1, 2, 1)),
            &[1]
        )
        .is_err());
        assert!(verify_remux(
            &before,
            &sample_media(100_000, Some(100.0), (1, 1, 0)),
            &[1]
        )
        .is_err());
        assert!(
            verify_remux(&before, &sample_media(100_000, Some(80.0), (1, 1, 1)), &[1]).is_err()
        );
        assert!(verify_remux(&before, &sample_media(100_000, None, (1, 1, 1)), &[1]).is_err());
    }

    #[test]
    fn sibling_temp_file_is_isolated_and_cleaned_on_drop() {
        let base = std::env::temp_dir().join(format!("dubstrip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("create test dir");
        let media = base.join("episode.mp4");
        fs::write(&media, b"original").expect("write original");
        let legacy = media.with_extension("dubstrip.tmp.mkv");
        fs::write(&legacy, b"unrelated").expect("write unrelated");

        let path_a;
        let path_b;
        {
            let a = create_sibling_temp_file(&media).expect("temp a");
            let b = create_sibling_temp_file(&media).expect("temp b");
            assert_ne!(a.path, b.path);
            assert_eq!(a.path.extension().and_then(|e| e.to_str()), Some("mp4"));
            assert_eq!(a.path.parent(), media.parent());
            path_a = a.path.clone();
            path_b = b.path.clone();
        }
        assert!(!path_a.exists());
        assert!(!path_b.exists());
        assert_eq!(fs::read(&legacy).expect("legacy survives"), b"unrelated");
        let _ = fs::remove_dir_all(&base);
    }
}
