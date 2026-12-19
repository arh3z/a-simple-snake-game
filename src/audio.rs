//! Sounds made in code: 16-bit mono WAV at 22 050 Hz, one note after another.
//! If a sound fails to load, the game runs without it.

use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};
use snake_core::Event;

const RATE: u32 = 22_050;
const VOLUME: f32 = 0.35;

/// Each note is (frequency in Hz, seconds).
const ATE: &[(f32, f32)] = &[(520.0, 0.05), (780.0, 0.07)];
#[allow(dead_code)] // EXPERIMENT: unused while the death sound is the eat sound.
const DIED: &[(f32, f32)] = &[(220.0, 0.12), (130.0, 0.22)];
const WON: &[(f32, f32)] = &[(523.0, 0.12), (659.0, 0.12), (784.0, 0.12), (1047.0, 0.12)];

/// Builds a WAV file: each note is a sine that fades out linearly.
pub fn wav(notes: &[(f32, f32)]) -> Vec<u8> {
    let mut pcm: Vec<i16> = Vec::new();
    for &(hz, secs) in notes {
        let len = (secs * RATE as f32) as usize;
        for i in 0..len {
            let t = i as f32 / RATE as f32;
            let fade = 1.0 - i as f32 / len as f32;
            let s = (std::f32::consts::TAU * hz * t).sin() * VOLUME * fade;
            pcm.push((s * i16::MAX as f32) as i16);
        }
    }
    let data_len = (pcm.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + pcm.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in pcm {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// The three sounds, and whether they are muted.
pub struct Sounds {
    ate: Option<Sound>,
    died: Option<Sound>,
    won: Option<Sound>,
    pub muted: bool,
}

impl Sounds {
    pub async fn load() -> Self {
        Sounds {
            ate: load("ate", ATE).await,
            // EXPERIMENT (temporary): the death sound uses the eat notes.
            died: load("died", ATE).await,
            won: load("won", WON).await,
            muted: false,
        }
    }

    pub fn play(&self, event: Event) {
        if self.muted {
            return;
        }
        let (name, sound) = match event {
            Event::Ate { .. } => ("ate", &self.ate),
            Event::Died { .. } => ("died", &self.died),
            Event::Won => ("won", &self.won),
        };
        macroquad::miniquad::info!("snake: play {name} (loaded: {})", sound.is_some());
        if let Some(sound) = sound {
            play_sound_once(sound);
        }
    }
}

async fn load(name: &str, notes: &[(f32, f32)]) -> Option<Sound> {
    match load_sound_from_bytes(&wav(notes)).await {
        Ok(sound) => {
            macroquad::miniquad::info!("snake: sound {name} loaded");
            Some(sound)
        }
        Err(e) => {
            macroquad::miniquad::error!("snake: sound {name} unavailable: {e:?}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_has_the_right_length() {
        let bytes = wav(&[(440.0, 0.5), (880.0, 0.25)]);
        let samples = (0.75 * RATE as f32) as usize;
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(bytes.len(), 44 + samples * 2);
    }
}
