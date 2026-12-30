use crate::ai::{normalize_lang_code, FilmOrigin};
use crate::probe::MediaInfo;
use crate::ui::{Action, TrackDecision};

fn keep_all(media: &MediaInfo, reason: &str) -> Vec<TrackDecision> {
    media
        .audio_streams
        .iter()
        .map(|s| TrackDecision {
            index: s.index,
            language: s.language.clone(),
            codec: s.codec.clone(),
            channels: s.channel_layout_label().to_string(),
            title: s.title.clone(),
            action: Action::Keep,
            reason: reason.to_string(),
        })
        .collect()
}

fn decide_single_stream(
    s: &crate::probe::AudioStream,
    first_index: u32,
    native_code: &str,
    has_native_match: bool,
) -> (Action, &'static str) {
    let norm_lang = normalize_lang_code(&s.language);
    let title_lower = s.title.to_lowercase();
    if s.is_und() {
        return (Action::Keep, "Unknown tag (Fail-safe preserved)");
    }
    if has_native_match {
        return if norm_lang == native_code {
            (Action::Keep, "Native theatrical track")
        } else {
            (Action::Strip, "Dubbed audio track")
        };
    }
    if s.is_original || title_lower.contains("original") {
        return (Action::Keep, "Original tag preserved");
    }
    if s.is_default {
        return (Action::Keep, "Default stream fallback");
    }
    if s.index == first_index {
        (Action::Keep, "Primary audio fallback")
    } else {
        (Action::Keep, "Preserved (Uncertain origin)")
    }
}

/// Evaluates all audio streams against the resolved native film origin and returns per-track decisions.
pub fn evaluate_audio_streams(media: &MediaInfo, origin: &FilmOrigin) -> Vec<TrackDecision> {
    if media.audio_streams.len() <= 1 {
        return keep_all(media, "Only audio stream");
    }
    if !origin.is_confident() {
        let reason = format!(
            "Preserved Multi (Origin confidence {}% < 80%)",
            origin.confidence
        );
        return keep_all(media, &reason);
    }
    let native_code = origin.native_lang_code.as_str();
    let has_native_match = media
        .audio_streams
        .iter()
        .any(|s| normalize_lang_code(&s.language) == native_code && native_code != "und");
    let first_index = media.audio_streams[0].index;
    let mut decisions: Vec<TrackDecision> = media
        .audio_streams
        .iter()
        .map(|s| {
            let (action, reason) =
                decide_single_stream(s, first_index, native_code, has_native_match);
            TrackDecision {
                index: s.index,
                language: s.language.clone(),
                codec: s.codec.clone(),
                channels: s.channel_layout_label().to_string(),
                title: s.title.clone(),
                action,
                reason: reason.to_string(),
            }
        })
        .collect();
    if !decisions.is_empty() && decisions.iter().all(|d| d.action != Action::Keep) {
        decisions[0].action = Action::Keep;
        decisions[0].reason = "Emergency single track keeper".to_string();
    }
    decisions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::AudioStream;
    use std::path::PathBuf;

    #[test]
    fn test_single_track_is_immune() {
        let media = MediaInfo {
            path: PathBuf::from("/test.mkv"),
            size_bytes: 1000,
            duration_secs: None,
            video_count: 1,
            subtitle_count: 1,
            audio_streams: vec![AudioStream {
                index: 1,
                codec: "aac".to_string(),
                channels: 2,
                language: "hin".to_string(),
                title: "Dub".to_string(),
                is_default: true,
                is_original: false,
            }],
        };
        let origin = FilmOrigin {
            title: "Test".to_string(),
            year: Some(2025),
            native_lang_code: "tel".to_string(),
            native_lang_name: "Telugu".to_string(),
            source: "Test".to_string(),
            confidence: 100,
        };

        let decisions = evaluate_audio_streams(&media, &origin);
        assert_eq!(decisions.len(), 1);
        assert_eq!(decisions[0].action, Action::Keep);
    }

    #[test]
    fn test_low_confidence_preserves_multi() {
        let media = MediaInfo {
            path: PathBuf::from("/test.mkv"),
            size_bytes: 1000,
            duration_secs: None,
            video_count: 1,
            subtitle_count: 1,
            audio_streams: vec![
                AudioStream {
                    index: 1,
                    codec: "aac".to_string(),
                    channels: 6,
                    language: "tam".to_string(),
                    title: "Tamil".to_string(),
                    is_default: true,
                    is_original: false,
                },
                AudioStream {
                    index: 2,
                    codec: "aac".to_string(),
                    channels: 6,
                    language: "hin".to_string(),
                    title: "Hindi".to_string(),
                    is_default: false,
                    is_original: false,
                },
            ],
        };
        let low_conf = FilmOrigin {
            title: "Test".to_string(),
            year: Some(2025),
            native_lang_code: "hin".to_string(),
            native_lang_name: "Hindi".to_string(),
            source: "Gemini AI".to_string(),
            confidence: 60,
        };

        let decisions = evaluate_audio_streams(&media, &low_conf);
        assert_eq!(decisions.len(), 2);
        assert!(decisions.iter().all(|d| d.action == Action::Keep));
    }
}
