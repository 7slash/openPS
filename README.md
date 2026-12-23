# openPS

A playable, sample-free concert grand in Rust. The first voicing takes the 2022 Yamaha CFX as its reference. Geometry, masses, losses and the acoustic response are estimates. See [the physical model](docs/model.md) for assumptions, equations and calibration work.
See the [research log](docs/research.md) for sources, experiments and listening checks, the [progress notes](docs/progress.md) for earlier revisions and the [0.7 simulation audit](docs/audit.md) for the original assessment.

<picture>
  <source media="(max-width: 700px)" srcset="docs/inside-openps-mobile.svg">
  <img src="docs/inside-openps.svg" width="100%" alt="Anatomy of openPS. The key action and felt hammers drive 243 strings across 88 keys. Bridges, soundboard, air, lid, dampers and pedals interact at 48,000 steps per second, without recorded samples.">
</picture>

## Play

Open **dist/openPS.app** on this Mac. Start with the **A**, **D** and **G** keys for C major, then hold **Space** as you release them. Click **?** or press **/** for the in-app guide.

| Input | Action |
|---|---|
| A W S E D F T G Y H U J K O L P ; ' | Chromatic notes starting at C4 on a US keyboard. The app uses physical key positions. Side shows the labels on the lower keyboard. |
| Z / X or left / right arrows | Move down or up one octave. At the bottom and top, only keys inside A0–C8 play. |
| Up / down arrows | Set computer-key velocity. |
| Mouse | Click or drag on the 88 keys. The front of a key plays louder. Drag a dial up or right to increase its value. |
| C / V / Space | Hold soft, sostenuto or sustain. Click a pedal to latch it. Sostenuto captures the keys down at the moment you press it. |
| R or Record | Start a stereo take. Press again to stop and save. |
| Command-O | Open a MIDI file and start playback. |
| Return | Pause or resume the loaded file. Replay from the beginning after it ends. |
| Escape | Stop playback, silence all notes and clear the pedals and room tail. |
| Command-Q | Quit. |

### Play a MIDI file

Drop a single `.mid` or `.midi` anywhere in the window, or click **Open MIDI**. The keyboard and pedals show the performance as it plays. You can play along, adjust the piano and record the combined sound. Start recording before opening a file to capture the first note.

Drag the timeline to seek. The times show positions in the original file. Use **−** and **+** to change speed from 50% to 150% in steps of 5 percentage points without changing pitch. Click the percentage to return to 100%. **Stop** rewinds and releases the file's keys and pedals. Keys you hold yourself stay down. On resume or seek, the piano strikes keys still held at the new position and restores the pedals. Earlier ringing strings are not reconstructed.

Standard MIDI File formats 0 and 1 are supported. All tracks and channels play the same piano, including any drum parts within A0–C8. Playback follows the file's tempo changes, velocities, sustain, sostenuto and soft pedal. The live controller curve leaves file velocities unchanged. Instrument changes, pitch bend and other expression controls are ignored. Files over 32 MiB, unsupported timing, excessive event counts and files without playable notes show an error. An unsuccessful load leaves the previous performance available.

### Record a take

Press **R** or click **Record** beside the pedals. The red timer counts recorded audio. Play from a MIDI controller, the computer keyboard or the on-screen keys. Leave time for the last notes to decay, then press **R** again or click **Stop**. Closing the window or quitting normally also finishes the take.

Click the gold **Take 001** label to reveal the file in Finder. **Takes** opens the folder before your first recording. The app creates numbered files such as `~/Music/openPS/openPS Take 001.wav` and never replaces a previous take.

Each take is a 48 kHz, 24-bit stereo WAV of the piano output, including volume, listening position, lid, room and pedal changes. The microphone, other apps and the Mac’s speaker volume are outside this path. For a direct comparison with another piano, record its output separately. Try the same phrase with a few isolated soft, medium and hard attacks before adding pedal.

Allow about 17.3 MB per minute. A take approaching the 4 GiB WAV limit stops after about 4 hours 8 minutes. If the writer falls over five seconds behind, capture stops and **Disk too slow** appears. The completed prefix remains in the folder. **Save failed** means the file could be incomplete or missing. Check free space and access to Music, then start another take.

### Adjust a sensitive MIDI keyboard

Play a few notes and watch **MIDI in → out** in the toolbar. Drag the **MIDI curve** graph down or left for a softer response and up or right for a louder response. Try **50% softer** to start. A strike of 64 will then send 48 to the hammer model. The percentage describes how far the curve is bent, not a fixed reduction in volume. The graph previews the mapping of the most recent incoming velocity as you adjust it. Before the first strike it previews velocity 64.

**Reset** restores the default linear response. The curve applies only to MIDI note-on velocity. It preserves releases, pedal values, minimum and maximum strikes, mouse dynamics and the computer keyboard's velocity control. It is shared across controllers and stored in `~/Library/Application Support/openPS/midi-curve` when you finish dragging.

### Playing dynamics

The [register adjustment](docs/model.md#touch-across-the-keyboard) gives the top octave a wider range between ordinary notes and accents. Try E7 at velocities 46, 70, 94 and 116 with the lid open and Room at zero. Let each sound fade before the next strike. The [measurements and listening notes](docs/research.md#what-changed) include all 88 keys.

Version 0.8 models the bass and long bridges at eight locations. The strings, soundboard and air under the lid push back on each other. Try holding A4 and G5 for five seconds in Strings with Room at zero, then playing a bass octave under the sustain pedal. Repeat a note softly, then at MIDI velocities 95, 110 and 127. The hammer felt spreads under pressure and the action keeps moving between strikes. The felt control changes how the hammer compresses. The MIDI curve sets how easily you reach that range from your controller.

### Camera angle

Choose **Side** for the whole instrument and a separate keyboard with shortcut labels. **Front** hides that keyboard and gives the space to the piano. Click or drag directly on the piano's keys in Front. Strikes near the front edge play louder. Keyboard shortcuts, MIDI playback, recording and pedals work in either view. You can switch cameras while playing. The **Listening position** buttons control the sound.

Held keys light up on the instrument and in the reflection above the keyboard. With the lid open or halfway up, each of a note's one, two or three strings lights along its own visible length. The rim, lid, dampers and braces block the light where they cover a wire. The closed lid hides all of the strings.

### Listening position

Use the three buttons under **Lid position**. Switch while holding a chord to hear the same strings from each position.

| Position | What you hear |
|---|---|
| **Player** (app default) | At the bench, with the hammer rail screened by the case and sound arriving from the board, rim and lid. |
| **Strings** | A wide pair above the strings, inside the lid. The direct sound arrives earlier and stays clear even with the lid closed. |
| **Hall** | A pair about four metres away. A narrower image, a softer attack and stronger reflections when Room is enabled. |

**Room starts at 0%** in all three positions. The dry signal includes the soundboard, case, lid and direct air paths. Turn Room up to enable the simulated room. Returning it to zero fades the reflections out and clears their history. The app opens with **Player**, the lid open and Hammer felt at **100% harder**. Turn Hammer felt back to **Balanced** and select **Strings** to revisit the previous starting sound. The library and offline scores still use balanced felt. The short demo and listening study use Strings, and the concert uses Player.

### Pedal sounds

All three pedal linkages move and excite the case, even if no keys are held. Each damper can touch individual vibrating wires and lift clear again. With a continuous sustain pedal, play a low chord and slowly release the pedal through its middle range. A switch pedal sends only the endpoints, so its physical speed cannot be inferred. The on-screen latches and computer keys also send full strokes.

### Audio and MIDI

The app sends stereo sound to the Mac's default audio output. The volume slider affects only openPS. The three lid positions change the direct sound and the reflected path. Hammer felt changes the strike, and Room sets the contribution of wall reflections.

Plug in a MIDI controller before or during play. The host scans CoreMIDI every second and accepts notes 21–108 on all channels, with independent velocity for each strike. CC64 is continuous sustain, CC66 is sostenuto and CC67 is soft. CC120, 121 and 123 are supported. All MIDI devices and channels share one set of held notes and pedals. Unplugging a device releases the MIDI holds across devices. Keyboard and mouse holds are tracked separately.

Explicit MIDI Note Off velocity sets the key return speed. A zero-velocity Note On uses a neutral release of 64. The live input queue places [timestamped packets](https://developer.apple.com/documentation/coremidi/miditimestamp) from the preceding buffer interval at corresponding frame offsets in the next block. This preserves timing within a chord at the cost of up to one buffer of extra latency. Older events and events without timestamps play at the first available frame in queue order. Future timestamps clamp to the block end. This is a live input path, with no sequencer lookahead.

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

For a quick listen, `--singles` plays one key at a time for 24 seconds. It uses Player with 100% harder felt, an open lid, no pedal and no room. Listen to C4, E4, G4, A4, C5, E5, G5 and C6 at velocity 74. From 13.38 seconds, A4 and E5 each repeat at velocities 48, 74 and 114. The same gain applies to the entire file. Pass `0 0` after the filename for the closed lid, or `38 100` for Room at 38% with the lid open.

Use `--balance` to measure all 88 notes at nine fixed MIDI velocities. It prints [stereo levels for six time windows](docs/research.md#repeat-the-measurements) as CSV. Use `--releases` for just the dry release and undamped decay checks.

The [diagnostic program](examples/diagnose.rs) opens with dry releases and [isolated strikes at the bench](docs/model.md#single-notes-at-the-bench), then checks [low chords and treble decay](docs/model.md#balance-at-the-wound-bass-break). It also measures the first 32 ms of the attack separately from the body of the note, compares accent levels and held notes in Strings, measures the simulated bass spectrum, tracks the first four partials through repeated soft, medium and hard strikes, checks treble overtone balance and compares dry and wet strikes in each position. The [action balance check](docs/model.md#action-balance-at-the-player) tracks the low thump beneath a treble note at all three positions with Room at 38%. The program runs offline with no audio device or reference files. See the [attack measurements](docs/model.md#pressure-across-the-ribs-and-the-first-32-ms) and [calibration results and limitations](docs/model.md#touch-and-sustain-in-strings).

The [timing example](examples/timing.rs) measures how long the engine takes to render 128-frame blocks after a simultaneous strike of 8, 20, 40 or 88 keys with full sustain. It checks both Strings with balanced felt and no room, and Player with 100% harder felt and Room at 38%. It reports the slowest block and how many took longer than 2.67 ms. It runs without audio hardware. Compare release builds with similar background load.

The 37-second concert demo, [*December Light*](src/offline/concert.rs), is an original solo in 6/8. It uses Player, Volume 92% and Room 68%. Listen for the single-line pickup, bass and melody balance, the wider chords from 17 seconds and the una corda return at 24 seconds. The last pedal release is at 35.34 seconds. All sound comes from the piano engine.

The 19-second listening study uses Strings. Room defaults to zero. Compare the repeated F5 and climbing treble at the start, the run above a sustained A1 at 3.2 seconds, rolled chords from 6.2 seconds, and the final release at 18.1 seconds. Keep the playback level fixed between renders.

Both scores accept an optional Room percentage followed by an optional Lid percentage, each from 0 to 100. The default is fully open. Use `68 0` for the same solo with the lid closed, or `0 50` for a dry render with the lid halfway up. These options apply only to the render. Each WAV command overwrites the specified output file.

The render command writes a 15-second, 48 kHz stereo PCM performance to the specified file, replacing it if it already exists. The offline path uses the portable engine. The preview command renders the window offscreen to openps-preview.png on macOS. Set OPENPS_PREVIEW to choose another path.

On macOS, the regular suite plays a repeated note with pedal through both the MIDI queue and the offline engine. It checks the two stereo signals sample by sample, then checks the saved 24-bit take against the same signal. This runs without audio hardware.

An additional opt-in test opens CoreMIDI and runs the actual audio callback. It injects a note into the input queue, captures a take in a temporary directory and replaces the output with silence before returning each buffer.

```sh
cargo test --offline --bin openps native_host_callbacks -- --ignored --nocapture
```

To check a complete MIDI performance against the audio device's buffer deadlines, supply a local file to the release test. Allow the full playing time. This test also silences the output. It reports late buffers and checks the final key and pedal state.

```sh
OPENPS_TEST_MIDI="/path/to/performance.mid" cargo test --release --offline --bin openps native_midi_file_playback -- --ignored --nocapture
```

### Piano artwork

The [concert grand model](art/cfx/README.md) is built in SolidCraft and lit offline in Blender. The app embeds two camera angles and three lid positions per angle. The [drawing code](src/mac/grand.rs) loads each portrait and its matching highlight coordinates on demand. It caches a bitmap at the display's pixel scale and draws the active keys and individual strings over it. These assets stay on the UI thread.

A normal build uses the checked-in assets. To regenerate them on macOS with SolidCraft and Blender installed, run the following from the project root. The last command replaces the six PNG and `.marks` pairs under `macos/grand` and tests them.

```sh
sh art/cfx/build.sh
python3 art/cfx/verify.py
sh art/cfx/app.sh
```

## Architecture and safety

- [Piano](src/lib.rs) owns its preallocated state. Call note_on, note_off or note_off_with_velocity, pedal and configure between calls to render. A future plug-in host can split a block at MIDI event offsets. The current engine runs at 48 kHz. DAW wrappers, arbitrary host rates and Windows and Linux desktop hosts remain future work.
- [String and action mechanics](src/strings.rs), [damper contact](src/strings/damper.rs), [pedal linkages](src/pedals.rs) and [the board and room](src/acoustics.rs) are part of the safe Rust library. The library forbids unsafe code. The [input queue](src/input.rs), [controls](src/mac/ui.rs) and [drawing of the instrument](src/mac/grand.rs) are safe Rust too.
- The four native bindings in [src/mac](src/mac) are the only code that uses unsafe Rust. The standard library does not expose native windows, drawing, MIDI or audio callbacks. Direct interoperation with Apple APIs requires declaring their ABIs, sending typed Objective-C messages and borrowing OS-owned buffers. Each boundary documents its lifetime and layout assumptions. The app bundles no third-party libraries, artwork, fonts or sound assets.
- [window.rs](src/mac/window.rs) registers an NSView on the main thread. [canvas.rs](src/mac/canvas.rs) lends a drawing context for one call and uses system UI fonts. See Apple's [Objective-C messaging](https://developer.apple.com/documentation/objectivec/objc_msgsend), [Core Graphics](https://developer.apple.com/documentation/coregraphics/cgcontext) and [Core Text](https://developer.apple.com/documentation/coretext/ctlinedraw(_:_:)) documentation.
- The [file reader](src/mac/player/smf.rs) merges tracks on a worker thread. The [player](src/mac/player.rs) schedules events by rendered frame. The UI prepares seeks and reclaims retired playback state through atomic pointer swaps in [audio.rs](src/mac/audio.rs). File loading, allocation and seeking through past events stay outside the audio callback.
- [audio.rs](src/mac/audio.rs) installs the [default output Audio Unit](https://developer.apple.com/library/archive/documentation/MusicAudio/Conceptual/CoreAudioOverview/SystemAudioUnits/SystemAudioUnits.html), validates the stereo buffer and grants one callback access to its owned engine. [midi.rs](src/mac/midi.rs) receives [CoreMIDI event lists](https://developer.apple.com/documentation/coremidi/midieventlist) with a capture-free [Apple block](https://clang.llvm.org/docs/Block-ABI-Apple.html). The bounded input queue avoids waiting or allocating in either callback. Overflow triggers an all-sound-off reset.
- [bundle.rs](examples/bundle.rs) generates the icon and follows the [macOS bundle layout](https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle). All files in dist and target are generated locally.
