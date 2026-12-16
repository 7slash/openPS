# openPS

A playable, sample-free concert grand in Rust. The first voicing takes the 2022 Yamaha CFX as its reference. Geometry, masses, losses and the acoustic response are estimates. See [the physical model](docs/model.md) for assumptions, equations and calibration work.

## Play

Open **dist/openPS.app** on this Mac. Start with the **A**, **D** and **G** keys for C major, then hold **Space** as you release them. Click **?** or press **/** for the in-app guide.

| Input | Action |
|---|---|
| A W S E D F T G Y H U J K O L P ; ' | Chromatic notes starting at C4 on a US keyboard. The app uses physical key positions and shows labels on the corresponding piano keys. |
| Z / X or left / right arrows | Move down or up one octave. At the bottom and top, only keys inside A0–C8 play. |
| Up / down arrows | Set computer-key velocity. |
| Mouse | Click or drag on the 88 keys. The front of a key plays louder. Drag a dial up or right to increase its value. |
| C / V / Space | Hold soft, sostenuto or sustain. Click a pedal to latch it. Sostenuto captures the keys down at the moment you press it. |
| Escape | Silence all notes and clear the pedals and room tail. |
| Command-Q | Quit. |

### Adjust a sensitive MIDI keyboard

Play a few notes and watch **MIDI in → out** in the toolbar. Drag the **MIDI curve** graph down or left for a softer response and up or right for a louder response. Try **50% softer** to start. A strike of 64 will then send 48 to the hammer model. The percentage describes how far the curve is bent, not a fixed reduction in volume. The graph previews the mapping of the most recent incoming velocity as you adjust it. Before the first strike it previews velocity 64.

**Reset** restores the default linear response. The curve applies only to MIDI note-on velocity. It preserves releases, pedal values, minimum and maximum strikes, mouse dynamics and the computer keyboard's velocity control. It is shared across controllers and stored in `~/Library/Application Support/openPS/midi-curve` when you finish dragging.

### Audio and MIDI

The app sends stereo sound to the Mac's default audio output. The volume slider affects only openPS. The three lid positions change the direct sound and the reflected path. Hammer felt changes the strike, and Room sets the contribution of wall reflections.

Plug in a MIDI controller before or during play. The host scans CoreMIDI every second and accepts notes 21–108 on all channels, with independent velocity for each strike. CC64 is continuous sustain, CC66 is sostenuto and CC67 is soft. CC120, 121 and 123 are supported. All MIDI devices and channels share one set of held notes and pedals. Unplugging a device releases the MIDI holds across devices. Keyboard and mouse holds are tracked separately. MIDI events take effect at the next audio buffer boundary.

## Build and test

Use a current stable Rust toolchain with edition 2024 support. The desktop host needs macOS 11 or newer and Apple's command line developer tools. Cargo needs no downloads for this project.

```sh
cargo build --release --offline
cargo run --release --offline --example bundle
```

The second command builds a locally signed application for the current Mac architecture. It uses the built-in sips, iconutil and codesign tools and requires a regular macOS session. No signing identity or network is required. The app has no installer or notarization.

```sh
cargo run --release --offline
cargo run --release --offline -- --render demo.wav
cargo run --release --offline -- --preview
cargo test --offline
cargo clippy --offline --all-targets -- -D warnings
```

The render command writes a 15-second, 48 kHz stereo PCM performance to the specified file, replacing it if it already exists. The offline path uses the portable engine. The preview command renders the window offscreen to openps-preview.png on macOS. Set OPENPS_PREVIEW to choose another path.

An additional opt-in test opens CoreMIDI and runs the actual audio callback. It injects a note into the input queue and replaces the output with silence before returning each buffer.

```sh
cargo test --offline --bin openps native_host_callbacks -- --ignored --nocapture
```

## Architecture and safety

- [Piano](src/lib.rs) owns its preallocated state. Call note_on, note_off, pedal and configure between calls to render. A future plug-in host can split a block at MIDI event offsets. The current engine runs at 48 kHz. DAW wrappers, arbitrary host rates and Windows and Linux desktop hosts remain future work.
- [String and action mechanics](src/strings.rs) and [the board and room](src/acoustics.rs) are part of the safe Rust library. The library forbids unsafe code. The [input queue](src/input.rs), [controls](src/mac/ui.rs) and [drawing of the instrument](src/mac/grand.rs) are safe Rust too.
- The four native bindings in [src/mac](src/mac) are the only code that uses unsafe Rust. The standard library does not expose native windows, drawing, MIDI or audio callbacks. Direct interoperation with Apple APIs requires declaring their ABIs, sending typed Objective-C messages and borrowing OS-owned buffers. Each boundary documents its lifetime and layout assumptions. The app bundles no third-party libraries, artwork, fonts or sound assets.
- [window.rs](src/mac/window.rs) registers an NSView on the main thread. [canvas.rs](src/mac/canvas.rs) lends a drawing context for one call and uses system UI fonts. See Apple's [Objective-C messaging](https://developer.apple.com/documentation/objectivec/objc_msgsend), [Core Graphics](https://developer.apple.com/documentation/coregraphics/cgcontext) and [Core Text](https://developer.apple.com/documentation/coretext/ctlinedraw(_:_:)) documentation.
- [audio.rs](src/mac/audio.rs) installs the [default output Audio Unit](https://developer.apple.com/library/archive/documentation/MusicAudio/Conceptual/CoreAudioOverview/SystemAudioUnits/SystemAudioUnits.html), validates the stereo buffer and grants one callback access to its owned engine. [midi.rs](src/mac/midi.rs) receives [CoreMIDI event lists](https://developer.apple.com/documentation/coremidi/midieventlist) with a capture-free [Apple block](https://clang.llvm.org/docs/Block-ABI-Apple.html). The bounded input queue avoids waiting or allocating in either callback. Overflow triggers an all-sound-off reset.
- [bundle.rs](examples/bundle.rs) generates the icon and follows the [macOS bundle layout](https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle). All files in dist and target are generated locally.
