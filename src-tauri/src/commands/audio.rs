use blay_core::model::settings::Language;
use blay_core::WindowKind;
use serde::Deserialize;
use tauri::ipc::Response;
use tauri::WebviewWindow;

use crate::commands::validation::ensure_window;
use crate::ipc::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceClipId {
    BlayGreet,
    WelcomeBack,
    Coffee,
    Pat,
    PokeHappy,
    PokeAnnoyed,
    ChargerIn,
    MoodGaspol,
    MoodMumet,
    MoodNgantuk,
    BreatheIn,
    BreatheOut,
    FocusDone,
    BreakAlert,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceClipInput {
    pub language: Language,
    pub clip: VoiceClipId,
}

fn embedded_voice_bytes(language: Language, clip: VoiceClipId) -> &'static [u8] {
    match (language, clip) {
        (Language::Id, VoiceClipId::BlayGreet) => {
            include_bytes!("../../assets/voices/id/blay_greet.mp3")
        }
        (Language::Id, VoiceClipId::WelcomeBack) => {
            include_bytes!("../../assets/voices/id/welcome_back.mp3")
        }
        (Language::Id, VoiceClipId::Coffee) => {
            include_bytes!("../../assets/voices/id/coffee.mp3")
        }
        (Language::Id, VoiceClipId::Pat) => {
            include_bytes!("../../assets/voices/id/pat.mp3")
        }
        (Language::Id, VoiceClipId::PokeHappy) => {
            include_bytes!("../../assets/voices/id/poke_happy.mp3")
        }
        (Language::Id, VoiceClipId::PokeAnnoyed) => {
            include_bytes!("../../assets/voices/id/poke_annoyed.mp3")
        }
        (Language::Id, VoiceClipId::ChargerIn) => {
            include_bytes!("../../assets/voices/id/charger_in.mp3")
        }
        (Language::Id, VoiceClipId::MoodGaspol) => {
            include_bytes!("../../assets/voices/id/mood_gaspol.mp3")
        }
        (Language::Id, VoiceClipId::MoodMumet) => {
            include_bytes!("../../assets/voices/id/mood_mumet.mp3")
        }
        (Language::Id, VoiceClipId::MoodNgantuk) => {
            include_bytes!("../../assets/voices/id/mood_ngantuk.mp3")
        }
        (Language::Id, VoiceClipId::BreatheIn) => {
            include_bytes!("../../assets/voices/id/breathe_in.mp3")
        }
        (Language::Id, VoiceClipId::BreatheOut) => {
            include_bytes!("../../assets/voices/id/breathe_out.mp3")
        }
        (Language::Id, VoiceClipId::FocusDone) => {
            include_bytes!("../../assets/voices/id/focus_done.mp3")
        }
        (Language::Id, VoiceClipId::BreakAlert) => {
            include_bytes!("../../assets/voices/id/break_alert.mp3")
        }
        (Language::En, VoiceClipId::BlayGreet) => {
            include_bytes!("../../assets/voices/en/blay_greet.mp3")
        }
        (Language::En, VoiceClipId::WelcomeBack) => {
            include_bytes!("../../assets/voices/en/welcome_back.mp3")
        }
        (Language::En, VoiceClipId::Coffee) => {
            include_bytes!("../../assets/voices/en/coffee.mp3")
        }
        (Language::En, VoiceClipId::Pat) => {
            include_bytes!("../../assets/voices/en/pat.mp3")
        }
        (Language::En, VoiceClipId::PokeHappy) => {
            include_bytes!("../../assets/voices/en/poke_happy.mp3")
        }
        (Language::En, VoiceClipId::PokeAnnoyed) => {
            include_bytes!("../../assets/voices/en/poke_annoyed.mp3")
        }
        (Language::En, VoiceClipId::ChargerIn) => {
            include_bytes!("../../assets/voices/en/charger_in.mp3")
        }
        (Language::En, VoiceClipId::MoodGaspol) => {
            include_bytes!("../../assets/voices/en/mood_gaspol.mp3")
        }
        (Language::En, VoiceClipId::MoodMumet) => {
            include_bytes!("../../assets/voices/en/mood_mumet.mp3")
        }
        (Language::En, VoiceClipId::MoodNgantuk) => {
            include_bytes!("../../assets/voices/en/mood_ngantuk.mp3")
        }
        (Language::En, VoiceClipId::BreatheIn) => {
            include_bytes!("../../assets/voices/en/breathe_in.mp3")
        }
        (Language::En, VoiceClipId::BreatheOut) => {
            include_bytes!("../../assets/voices/en/breathe_out.mp3")
        }
        (Language::En, VoiceClipId::FocusDone) => {
            include_bytes!("../../assets/voices/en/focus_done.mp3")
        }
        (Language::En, VoiceClipId::BreakAlert) => {
            include_bytes!("../../assets/voices/en/break_alert.mp3")
        }
    }
}

/// Returns an embedded offline voice-pack clip as raw MP3 bytes for Web Audio
/// `decodeAudioData` playback (keeps `media-src 'none'` CSP intact with zero
/// network requests or filesystem reads).
#[tauri::command]
pub fn get_voice_clip(window: WebviewWindow, input: VoiceClipInput) -> Result<Response, AppError> {
    ensure_window(
        &window,
        &[WindowKind::Main, WindowKind::Widget, WindowKind::Relax],
    )?;
    let bytes = embedded_voice_bytes(input.language, input.clip);
    Ok(Response::new(bytes.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_voice_clips_are_valid_non_empty_mp3_audio() {
        let clips = [
            VoiceClipId::BlayGreet,
            VoiceClipId::WelcomeBack,
            VoiceClipId::Coffee,
            VoiceClipId::Pat,
            VoiceClipId::PokeHappy,
            VoiceClipId::PokeAnnoyed,
            VoiceClipId::ChargerIn,
            VoiceClipId::MoodGaspol,
            VoiceClipId::MoodMumet,
            VoiceClipId::MoodNgantuk,
            VoiceClipId::BreatheIn,
            VoiceClipId::BreatheOut,
            VoiceClipId::FocusDone,
            VoiceClipId::BreakAlert,
        ];
        for lang in [Language::Id, Language::En] {
            for clip in clips {
                let bytes = embedded_voice_bytes(lang, clip);
                assert!(
                    bytes.len() > 2_000,
                    "voice clip {:?}/{:?} unexpectedly small ({} bytes)",
                    lang,
                    clip,
                    bytes.len()
                );
                let is_mp3 =
                    (bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0) || &bytes[..3] == b"ID3";
                assert!(
                    is_mp3,
                    "voice clip {:?}/{:?} does not start with valid MP3 header",
                    lang, clip
                );
            }
        }
    }
}
