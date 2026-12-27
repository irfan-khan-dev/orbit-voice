//! orbit-voice [--voice NAME] [--out FILE.wav] "text", or --list. Without a text it reads what is piped in.
use orbit_voice::{PARAGRAPH, RATE, Reader, VOICES};
use std::io::Read;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut voice, mut out, mut model, mut text) = (VOICES[0].name.to_string(), "out.wav".to_string(), "model/phonon.gguf".to_string(), String::new());
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--voice" => voice = value()?,
            "--out" => out = value()?,
            "--model" => model = value()?,
            "--list" => { for v in VOICES { println!("{:9} {:5}  {}", v.name, if v.woman { "woman" } else { "man" }, v.about); } return Ok(()); }
            _ if a.starts_with("--") => return Err(format!("unknown option {a}").into()),
            _ => text = a,
        }
    }
    if !VOICES.iter().any(|v| v.name == voice) { return Err(format!("no voice {voice}; see --list").into()); }
    if text.is_empty() { std::io::stdin().read_to_string(&mut text)?; }
    if !text.contains(char::is_alphanumeric) { return Err("there is nothing to read".into()); }
    let reader = Reader::open(&model).map_err(|e| format!("{e}\nGet the weights first: ./get-model.sh"))?;
    let mut sound = vec![];
    for paragraph in text.split("\n\n") { for part in reader.read(paragraph, &voice, PARAGRAPH)? { sound.extend(part?); } }
    ptts::wav::write_wav_file(&out, &sound, RATE)?;
    println!("{out}: {:.1} seconds", sound.len() as f32 / RATE as f32);
    Ok(())
}
