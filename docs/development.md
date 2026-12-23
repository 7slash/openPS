# Developing openPS

[Back to openPS](../README.md) · [Rendering](#run-render-and-test) · [Diagnostics](#diagnostics) · [Audio tests](#audio-device-tests) · [Artwork](#piano-artwork) · [Architecture](#architecture-and-safety)

Run these commands from the repository root.

## Build the Mac app

Use a current stable Rust toolchain with edition 2024 support. The desktop host needs macOS 11 or newer and Apple's command line developer tools. Cargo needs no downloads for this project.

```sh
cargo build --release --offline
cargo run --release --offline --example bundle
```

The second command builds a locally signed application for the current Mac architecture. It uses the built-in sips, iconutil and codesign tools and requires a regular macOS session. No signing identity or network is required. The app has no installer or notarization.

## Run, render and test

```sh
cargo run --release --offline
cargo run --release --offline -- --render demo.wav
cargo run --release --offline -- --singles single-keys.wav
cargo run --release --offline -- --study study.wav
cargo run --release --offline -- --study study-room.wav 38
cargo run --release --offline -- --concert december-light.wav
cargo run --release --offline -- --concert december-light-closed.wav 68 0
cargo run --release --offline -- --preview
cargo test --offline
cargo run --release --offline --example diagnose
cargo run --release --offline --example diagnose -- --balance > target/balance.csv
cargo run --release --offline --example timing
cargo clippy --offline --all-targets -- -D warnings
```

### Listening studies

For a quick listen, `--singles` plays one key at a time for 24 seconds. It uses Player with 100% harder felt, an open lid, no pedal and no room. Listen to C4, E4, G4, A4, C5, E5, G5 and C6 at velocity 74. From 13.38 seconds, A4 and E5 each repeat at velocities 48, 74 and 114. The same gain applies to the entire file. Pass `0 0` after the filename for the closed lid, or `38 100` for Room at 38% with the lid open.

### Diagnostics

Use `--balance` to measure all 88 notes at nine fixed MIDI velocities. It prints [stereo levels for six time windows](research.md#repeat-the-measurements) as CSV. Use `--releases` for just the dry release and undamped decay checks.

The [diagnostic program](../examples/diagnose.rs) opens with dry releases and [isolated strikes at the bench](model.md#single-notes-at-the-bench), then checks [low chords and treble decay](model.md#balance-at-the-wound-bass-break). It also measures the first 32 ms of the attack separately from the body of the note, compares accent levels and held notes in Strings, measures the simulated bass spectrum, tracks the first four partials through repeated soft, medium and hard strikes, checks treble overtone balance and compares dry and wet strikes in each position. The [action balance check](model.md#action-balance-at-the-player) tracks the low thump beneath a treble note at all three positions with Room at 38%. The program runs offline with no audio device or reference files. See the [attack measurements](model.md#pressure-across-the-ribs-and-the-first-32-ms) and [calibration results and limitations](model.md#touch-and-sustain-in-strings).

The [timing example](../examples/timing.rs) measures how long the engine takes to render 128-frame blocks after a simultaneous strike of 8, 20, 40 or 88 keys with full sustain. It checks both Strings with balanced felt and no room, and Player with 100% harder felt and Room at 38%. It reports the slowest block and how many took longer than 2.67 ms. It runs without audio hardware. Compare release builds with similar background load.

### Offline scores

The 37-second concert demo, [*December Light*](../src/offline/concert.rs), is an original solo in 6/8. It uses Player, Volume 92% and Room 68%. Listen for the single-line pickup, bass and melody balance, the wider chords from 17 seconds and the una corda return at 24 seconds. The last pedal release is at 35.34 seconds. All sound comes from the piano engine.

The 19-second listening study uses Strings. Room defaults to zero. Compare the repeated F5 and climbing treble at the start, the run above a sustained A1 at 3.2 seconds, rolled chords from 6.2 seconds, and the final release at 18.1 seconds. Keep the playback level fixed between renders.

Both scores accept an optional Room percentage followed by an optional Lid percentage, each from 0 to 100. The default is fully open. Use `68 0` for the same solo with the lid closed, or `0 50` for a dry render with the lid halfway up. These options apply only to the render. Each WAV command overwrites the specified output file.

The render command writes a 15-second, 48 kHz stereo PCM performance to the specified file, replacing it if it already exists. The offline path uses the portable engine. The preview command renders the window offscreen to openps-preview.png on macOS. Set OPENPS_PREVIEW to choose another path.

### Audio device tests

On macOS, the regular suite plays a repeated note with pedal through both the MIDI queue and the offline engine. It checks the two stereo signals sample by sample, then checks the saved 24-bit take against the same signal. This runs without audio hardware.

An additional opt-in test opens CoreMIDI and runs the actual audio callback. It injects a note into the input queue, captures a take in a temporary directory and replaces the output with silence before returning each buffer.

```sh
cargo test --offline --bin openps native_host_callbacks -- --ignored --nocapture
```

To check a complete MIDI performance against the audio device's buffer deadlines, supply a local file to the release test. Allow the full playing time. This test also silences the output. It reports late buffers and checks the final key and pedal state.

```sh
OPENPS_TEST_MIDI="/path/to/performance.mid" cargo test --release --offline --bin openps native_midi_file_playback -- --ignored --nocapture
```

## Piano artwork

The [concert grand model](../art/cfx/README.md) is built in SolidCraft and lit offline in Blender. The app embeds two camera angles and three lid positions per angle. The [drawing code](../src/mac/grand.rs) loads each portrait and its matching highlight coordinates on demand. It caches a bitmap at the display's pixel scale and draws the active keys and individual strings over it. These assets stay on the UI thread.

A normal build uses the checked-in assets. To regenerate them on macOS with SolidCraft and Blender installed, run the following from the project root. The last command replaces the six PNG and `.marks` pairs under `macos/grand` and tests them.

```sh
sh art/cfx/build.sh
python3 art/cfx/verify.py
sh art/cfx/app.sh
```

## Architecture and safety

- [Piano](../src/lib.rs) owns its preallocated state. Call note_on, note_off or note_off_with_velocity, pedal and configure between calls to render. A future plug-in host can split a block at MIDI event offsets. The current engine runs at 48 kHz. DAW wrappers, arbitrary host rates and Windows and Linux desktop hosts remain future work.
- [String and action mechanics](../src/strings.rs), [damper contact](../src/strings/damper.rs), [pedal linkages](../src/pedals.rs) and [the board and room](../src/acoustics.rs) are part of the safe Rust library. The library forbids unsafe code. The [input queue](../src/input.rs), [controls](../src/mac/ui.rs) and [drawing of the instrument](../src/mac/grand.rs) are safe Rust too.
- The four native bindings in [src/mac](../src/mac) are the only code that uses unsafe Rust. The standard library does not expose native windows, drawing, MIDI or audio callbacks. Direct interoperation with Apple APIs requires declaring their ABIs, sending typed Objective-C messages and borrowing OS-owned buffers. Each boundary documents its lifetime and layout assumptions. The app bundles no third-party libraries, artwork, fonts or sound assets.
- [window.rs](../src/mac/window.rs) registers an NSView on the main thread. [canvas.rs](../src/mac/canvas.rs) lends a drawing context for one call and uses system UI fonts. See Apple's [Objective-C messaging](https://developer.apple.com/documentation/objectivec/objc_msgsend), [Core Graphics](https://developer.apple.com/documentation/coregraphics/cgcontext) and [Core Text](https://developer.apple.com/documentation/coretext/ctlinedraw(_:_:)) documentation.
- The [file reader](../src/mac/player/smf.rs) merges tracks on a worker thread. The [player](../src/mac/player.rs) schedules events by rendered frame. The UI prepares seeks and reclaims retired playback state through atomic pointer swaps in [audio.rs](../src/mac/audio.rs). File loading, allocation and seeking through past events stay outside the audio callback.
- [audio.rs](../src/mac/audio.rs) installs the [default output Audio Unit](https://developer.apple.com/library/archive/documentation/MusicAudio/Conceptual/CoreAudioOverview/SystemAudioUnits/SystemAudioUnits.html), validates the stereo buffer and grants one callback access to its owned engine. [midi.rs](../src/mac/midi.rs) receives [CoreMIDI event lists](https://developer.apple.com/documentation/coremidi/midieventlist) with a capture-free [Apple block](https://clang.llvm.org/docs/Block-ABI-Apple.html). The bounded input queue avoids waiting or allocating in either callback. Overflow triggers an all-sound-off reset.
- [bundle.rs](../examples/bundle.rs) generates the icon and follows the [macOS bundle layout](https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle). All files in dist and target are generated locally.
