# orbit-voice

Ten natural English voices that read text aloud on your own device, in Rust. No internet, no API key, no account.

- **5 women, 5 men.** Listen in [`samples/`](samples).
- **No filters.** The pauses inside a text are the voice's own. Only two things are set: the volume (one fixed number per voice, so that they are about equally loud) and the length of the silence at the very end.
- **Starts while it is still thinking.** The sound comes piece by piece.
- **Reads** times, dates, money, units, links and phone numbers.

The sound comes from [Phonon 31M](https://huggingface.co/gradium/phonon-31m-en) by Gradium, run by Gradium's own Rust engine [`ptts`](https://github.com/gradium-ai/xn-ptts). This project picks ten of its [voices](https://huggingface.co/gradium/phonon-voices), makes them equally loud and gives them a small, simple door.

## Try it

You need [Rust](https://rustup.rs) 1.88 or newer. `get-model.sh` downloads the voice weights once (64.5 MB) and checks them.

```
./get-model.sh
cargo run --release -- "Hello! This is my new voice." --voice preston --out hello.wav
```

On your own computer, `RUSTFLAGS="-C target-cpu=native"` in front of `cargo` made it nearly twice as fast on the computer it was tested on.

## Voices

| Women | Sound | Men | Sound |
|---|---|---|---|
| harper | friendly, modern | preston | deep, steady |
| everly | soft, relaxed | sterling | warm, a storyteller |
| delia | low, sincere | trevor | warm, lively |
| imogen | British, friendly | easton | young, clear |
| marlowe | young, bubbly | russell | full of energy |

## Use it in your Rust program

```rust
let reader = orbit_voice::Reader::open("model/phonon.gguf")?;
for sound in reader.read("Hello! How are you today?", "harper", orbit_voice::SENTENCE)? {
    let sound: Vec<f32> = sound?; // one channel, 24000 values a second: play it or save it
}
```

## Good to know

- English only.
- Do not use it to pretend to be a real person, or to hide that a computer is speaking.
- The weights are 64.5 MB, and it uses about 300 MB of memory while it reads.
- For Android phones build with `-C target-feature=+dotprod,+fp16`; it then needs a 64-bit chip from about 2019 or later.
- Tests: `./get-model.sh`, then `cargo test --release`.

## Licence

The code is [MIT](LICENSE). The voices, the weights and the files in `phonon/` are Gradium's, [Apache 2.0](LICENSE-APACHE). See [NOTICE](NOTICE).
