//! Ten natural English voices that read text aloud on your own device.
//!
//! The sound comes from Phonon 31M by Gradium, run by Gradium's own Rust engine, `ptts`. This crate picks ten of its
//! voices, brings them to one loudness and hands the sound over while it is still being made. Nothing else touches the sound.
//!
//! ```no_run
//! let reader = orbit_voice::Reader::open("model/phonon.gguf")?;
//! for sound in reader.read("Hello! How are you today?", "harper", orbit_voice::SENTENCE)? {
//!     let sound: Vec<f32> = sound?; // one channel, 24000 values a second
//! }
//! # Ok::<(), orbit_voice::Error>(())
//! ```
use ptts::preprocess::Lang;
use ptts::synth::{DeviceKind, Quant, SpeechOptions, SpeechStream, Synth};
pub use ptts::{Error, Result};
use ptts::{tok::Tok, tts_model::TTSConfig};
use std::path::Path;

/// Values a second in the sound.
pub const RATE: u32 = 24000;
/// Seconds of silence kept after a sentence. The next one starts with about 0.13 s of its own, which together is the
/// pause the engine itself makes between two sentences.
pub const SENTENCE: f32 = 0.35;
/// The same after the last sentence of a paragraph.
pub const PARAGRAPH: f32 = 0.75;
/// Anything softer than this is silence.
const QUIET: f32 = 0.004;

pub struct Voice {
    pub name: &'static str,
    pub woman: bool,
    pub about: &'static str,
    /// Brings every voice to the same loudness: one fixed number, so the sound itself stays as it is.
    gain: f32,
    file: &'static [u8],
}

macro_rules! voices { ($($name:literal $woman:literal $gain:literal $about:literal)*) => { &[$(Voice {
    name: $name, woman: $woman, about: $about, gain: $gain, file: include_bytes!(concat!("../voices/", $name, ".safetensors")),
}),*] } }

/// The first one is the normal voice.
pub const VOICES: &[Voice] = voices! {
    "harper"   true  1.14 "Friendly and modern"
    "everly"   true  1.19 "Soft and relaxed"
    "delia"    true  1.11 "Low and sincere"
    "imogen"   true  1.01 "British and friendly"
    "marlowe"  true  1.24 "Young and bubbly"
    "preston"  false 1.12 "Deep and steady"
    "sterling" false 1.05 "Warm, a storyteller"
    "trevor"   false 1.16 "Warm and lively"
    "easton"   false 1.17 "Young, clear and strong"
    "russell"  false 1.07 "Full of energy, a coach"
};

pub struct Reader(Synth);

impl Reader {
    /// Loads the engine. `weights` is Phonon's `model.q8.gguf` (see `get-model.sh`); its name must end in `.gguf`.
    pub fn open(weights: impl AsRef<Path>) -> Result<Reader> {
        let config: TTSConfig = serde_json::from_str(include_str!("../phonon/config.json")).map_err(|e| Error::InvalidData(e.to_string()))?;
        let words = Tok::from_bytes(include_bytes!("../phonon/tokenizer.json"))?;
        let mut synth = Synth::builder(config, weights.as_ref(), Lang::En)
            .tokenizer(Box::new(words)).device(DeviceKind::Cpu).quant(Quant::Q80).build()?;
        for v in VOICES {
            // The 256000 last bytes of a voice file are its 512 x 125 numbers.
            let numbers: Vec<f32> = v.file[v.file.len() - 256_000..].as_chunks().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
            synth.add_voice_from_latents(v.name, &numbers, 512, 125)?;
        }
        Ok(Reader(synth))
    }

    /// Reads `text` with one of [`VOICES`] (the first one if there is no such voice) and ends with `pause` seconds of silence.
    /// The sound comes piece by piece while it is made. Text without a letter or number gives no sound.
    pub fn read(&self, text: &str, voice: &str, pause: f32) -> Result<Speech> {
        let v = VOICES.iter().find(|v| v.name == voice).unwrap_or(&VOICES[0]);
        let text = tidy(text);
        let stream = match text.chars().any(char::is_alphanumeric) {
            true => Some(self.0.stream_with(&text, &SpeechOptions::default().voice(v.name))?),
            false => None,
        };
        Ok(Speech { stream, gain: v.gain, held: vec![], pause: (pause.max(0.0) * RATE as f32) as usize })
    }
}

/// The sound, piece by piece. Dropping it stops the work.
pub struct Speech { stream: Option<SpeechStream>, gain: f32, held: Vec<f32>, pause: usize }

impl Iterator for Speech {
    type Item = Result<Vec<f32>>;

    /// Silence is held back until more sound follows, so that only the silence at the very end is shortened or made longer.
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.stream.as_mut()?.next() {
                Some(Ok(new)) => {
                    self.held.extend(new.iter().map(|x| (x * self.gain).clamp(-1.0, 1.0)));
                    let sound = self.held.iter().rposition(|x| x.abs() > QUIET).map_or(0, |i| i + 1);
                    if sound > 0 { return Some(Ok(self.held.drain(..sound).collect())); }
                }
                Some(Err(e)) => { self.stream = None; return Some(Err(e)); }
                None => {
                    self.stream = None;
                    let mut end = std::mem::take(&mut self.held);
                    end.truncate(self.pause);
                    let n = end.len();
                    for (i, x) in end.iter_mut().rev().take(240).enumerate() { *x *= i as f32 / n.min(240) as f32; }
                    end.resize(self.pause, 0.0);
                    return Some(Ok(end));
                }
            }
        }
    }
}

/// The few things the engine reads wrong: "e.g.", "i.e.", arrows and names_like_this.
fn tidy(text: &str) -> String {
    let mut t = text.to_string();
    for (from, to) in [("e.g.", "for example"), ("E.g.", "For example"), ("i.e.", "that is"), ("I.e.", "That is"), ("→", " to "), ("->", " to ")] { t = t.replace(from, to); }
    t.split_inclusive(char::is_whitespace).map(|w| if w.contains(['@', '/']) { w.into() } else { w.replace('_', " ") }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidies_only_what_is_wrong() {
        assert_eq!(tidy("Fruit, e.g. apples → pie. Run get_user_name(), mail a_b@c.com.\n\nIt costs 5.20."), "Fruit, for example apples  to  pie. Run get user name(), mail a_b@c.com.\n\nIt costs 5.20.");
    }

    /// Needs the weights: `./get-model.sh`, then `cargo test --release`.
    #[test]
    fn every_voice_speaks() {
        let r = Reader::open("model/phonon.gguf").unwrap();
        let mut seen: Vec<Vec<f32>> = vec![];
        for v in VOICES {
            let parts: Vec<Vec<f32>> = r.read("Hello there, my friend.", v.name, SENTENCE).unwrap().map(Result::unwrap).collect();
            assert!(parts.len() > 3, "{} comes in one piece", v.name);
            let all = parts.concat();
            let end = (SENTENCE * RATE as f32) as usize;
            assert!((RATE as usize..4 * RATE as usize).contains(&all.len()), "{} is {} long", v.name, all.len());
            assert!(all[all.len() - end..].iter().all(|x| x.abs() <= QUIET) && all.iter().all(|x| x.abs() < 0.99), "{}", v.name);
            assert!(!seen.contains(&all), "{} is a copy", v.name);
            seen.push(all);
        }
        let read = |t: &str, v: &str| r.read(t, v, SENTENCE).unwrap().map(Result::unwrap).collect::<Vec<_>>().concat();
        assert!(read("🎉🎉", "harper").is_empty() && read("", "harper").is_empty() && read("...", "harper").is_empty());
        assert!(read("Hi.", "nobody").len() > 9000);
        assert!(read(&"and then he went on ".repeat(40), "preston").len() > 30 * RATE as usize, "a sentence without an end is read to the end");
        drop(r.read("This one is stopped after the first piece of sound.", "russell", 0.0).unwrap().next());
    }
}
