# Developer guide

[openPS](../README.md) · [Build](#build-the-mac-app) · [Offline audio](#offline-scores) · [Diagnostics](#diagnostics) · [Device tests](#audio-device-tests) · [Architecture and safety](#architecture-and-safety)

Run all commands from the root directory of the repository.

## Build the Mac app

The desktop application requires macOS 11 or later and the Apple Command Line Tools. Use a stable Rust toolchain that supports the 2024 edition. Cargo does not need network access for this project.

1. Build the executable.

   ```sh
   cargo build --release --offline
   ```

2. To make a local application bundle, run this command in a macOS user session.

   ```sh
   cargo run --release --offline --example bundle
   ```

3. Make sure that the output path is `dist/openPS.app`.

The [bundle program](../examples/bundle.rs) creates the icon and uses the [macOS bundle layout](https://developer.apple.com/documentation/bundleresources/placing-content-in-a-bundle). It uses `sips`, `iconutil`, and `codesign`. The local bundle has an ad hoc signature for the current architecture. This procedure does not include Developer ID signing or notarization.

## Build the Windows app

The app requires 64-bit Windows 10 version 1703 or later. Use a stable Rust toolchain. The MSVC toolchain is the default. Cargo does not need network access for this project.

```sh
cargo build --release --offline
```

The result is `target\release\openps.exe`, a single file with the piano models, icon, version and manifest inside. It uses only DLLs that are part of Windows, and a graphics driver with OpenGL 3.3. It is not signed, so SmartScreen can show a warning on another computer.

To build on Linux, install MinGW-w64 and the `x86_64-pc-windows-gnu` target. Add `--target x86_64-pc-windows-gnu` to the command.

[build.rs](../build.rs) links the compiled resources in `windows`. After a change to the icon, version or manifest, run `sh windows/resources.sh`.

## Run, render and test

To start the application from the terminal, run this command.

```sh
cargo run --release --offline
```

To make an image of the window without a visible window, run this command on macOS or Windows.

```sh
cargo run --release --offline -- --preview
```

The default file name is `openps-preview.png`. To use a different path, set `OPENPS_PREVIEW` before you run the command.

### Offline scores

**CAUTION**

Each command replaces the output file. Use a different file name for each result that you must keep.

Select one command from the examples below. The engine writes a 48 kHz, 16-bit stereo PCM WAV file without an audio device.

```sh
cargo run --release --offline -- --render demo.wav
cargo run --release --offline -- --singles single-keys.wav
cargo run --release --offline -- --study study.wav
cargo run --release --offline -- --concert december-light.wav
```

| Option | Duration | Position | Hammer felt | Material |
|---|---:|---|---|---|
| `--render` | 15 s | Strings | Balanced | Short demonstration |
| `--singles` | 24 s | Player | 100% harder | Individual notes without pedal |
| `--study` | 19 s | Strings | Balanced | Treble, bass, and chords |
| `--concert` | 37 s | Player | Balanced | [December Light](../src/offline/concert.rs), a solo in 6/8 at 92% volume |

For `--singles`, `--study`, and `--concert`, the first optional number after the path sets **Room**. The second sets **Lid position**. Use integers from 0 to 100. The lid starts fully open. The default room level is 68% for `--concert` and 0% for the other two scores.

The first example uses 38% room with the lid open. The second uses 68% room with the lid closed.

```sh
cargo run --release --offline -- --study study-room.wav 38
cargo run --release --offline -- --concert december-light-closed.wav 68 0
```

### Listening studies

Keep the playback level constant between files.

| Score | Time | What to compare |
|---|---|---|
| `--singles` | Start | C4, E4, G4, A4, C5, E5, G5, and C6 at velocity 74 |
| `--singles` | 12.98 s | A4 and E5 at velocities 48, 74, and 114 |
| `--study` | Start | Repeated F5 and the subsequent higher notes |
| `--study` | 3.2 s | Fast notes above a sustained A1 |
| `--study` | 6.2 s and 18.1 s | Rolled chords and final release |
| `--concert` | Start and 17 s | Balance between the bass and melody before and during the wider chords |
| `--concert` | 24 s and 35.34 s | Return of the soft pedal and final pedal release |

### Diagnostics

Run the automated tests. Then run the static analysis.

```sh
cargo test --offline
cargo clippy --offline --all-targets -- -D warnings
```

Use the [diagnostic program](../examples/diagnose.rs) for acoustic measurements. It requires no audio device or reference recordings.

```sh
cargo run --release --offline --example diagnose
cargo run --release --offline --example diagnose -- --releases
cargo run --release --offline --example diagnose -- --balance > target/balance.csv
```

| Option | Result |
|---|---|
| No option | Full set of measurements for the action, strings, soundboard, and room |
| `--releases` | Release with the room off and decay of notes without dampers |
| `--balance` | CSV data for [six time intervals](research.md#repeat-the-measurements), 88 keys, and nine velocities |

For a change in tone, compare the [first 32 ms](model.md#pressure-across-the-ribs-and-the-first-32-ms) with the [sustained sound](model.md#touch-and-sustain-in-strings). For a mechanical sound below a treble note, check the [action](model.md#action-balance-at-the-player). For a change in level between adjacent notes, check [individual notes](model.md#single-notes-at-the-bench) and the [bass transition](model.md#balance-at-the-wound-bass-break).

### Processing time

Run the [timing program](../examples/timing.rs) with approximately the same system load for each build.

```sh
cargo run --release --offline --example timing
```

The program strikes 8, 20, 40, or 88 keys simultaneously at velocity 90 with full sustain. It uses **Strings** with balanced felt and no room. It repeats the test in **Player** with the hardest felt and 38% room.

At 48 kHz, the time available for 128 frames is approximately 2.67 ms. Check `max` for the longest time and `late` for the number of blocks that exceeded this limit. The program measures the engine only.

### Audio device tests

On macOS and Windows, the regular test suite compares a repeated note with pedal through two paths. It compares the MIDI queue output with the offline output one sample at a time. It also checks the 24-bit recording. These tests do not use audio hardware.

The two optional tests use the audio device. They replace the output with silence before the callback returns each buffer.

1. To check MIDI input and the audio callback, run this command.

   ```sh
   cargo test --offline --bin openps native_host_callbacks -- --ignored --nocapture
   ```

   The test puts a note in the queue and saves a take in a temporary directory.

2. For a complete performance, replace the example path with the path to a local MIDI file.

   ```sh
   OPENPS_TEST_MIDI="/path/to/performance.mid" cargo test --release --offline --bin openps native_midi_file_playback -- --ignored --nocapture
   ```

3. Wait for the full duration of the performance.
4. Check the number of late buffers and the final state of the keys and pedals.

## Piano artwork

The `models` folder holds one `.scene` file for each piano and camera, about 260 MB in total. They are part of the program, so a build needs them and the executable is approximately 280 MB. A normal build does not need Blender.

The [live view](../src/live/mod.rs) draws the models off screen with OpenGL 3.3 and hands the picture to the [piano display](../src/host/grand.rs). The cameras do not move. Thus, the light on wood, metal and felt is computed once with Blender and stored in the surfaces. The program calculates the grain, the moving parts and the reflections in the lacquer.

To look at a piano without a window, run this command. The arguments are the piano, the view, the lid angle in degrees, the width and the output file. Note numbers after the file name press keys.

```sh
cargo run --release --offline --example stage -- boesendorfer front 32 1300 target/front.ppm 60 64 67
```

**CAUTION**

The commands in the [model instructions](../art/cfx/README.md#live-models) replace the files in `models`. A complete calculation can take hours.

### Compare the pianos

```sh
cargo run --release --offline --example pianos
cargo run --release --offline --example resonance -- yamaha
```

The first program lists the level, tail and peak of single notes. The second measures how loudly a held string answers another note.

## Architecture and safety

The [Rust library](../src/lib.rs) calculates the sound. The host supplies events and audio buffers. Live playback and offline output use the same `Piano` type at 48 kHz. The project does not include a DAW plug-in or a desktop host for Linux.

### Engine interface

Each `Piano` instance owns its memory. One stereo frame contains two `f32` values.

1. Call `Piano::new`, or `Piano::of` for a different piano, before the first audio callback.
2. Call `configure` to set the initial controls.
3. Call `render` for the frames before the next event.
4. At the event frame, call the applicable method from the table.
5. Repeat steps 3 and 4 for the remaining events.
6. Call `render` for the remaining frames in the buffer.

| Event | Method |
|---|---|
| Key strike | `note_on` |
| Key release | `note_off` or `note_off_with_velocity` |
| Pedal movement | `pedal` |
| Change to a control | `configure` |
| Immediate stop | `silence` |

The library prohibits unsafe Rust. It contains the [four pianos](../src/make.rs), [strings and action](../src/strings.rs), [dampers](../src/strings/damper.rs), [pedals](../src/pedals.rs), and [acoustics](../src/acoustics.rs). The [input queue](../src/input.rs), [controls](../src/host/ui.rs), and [piano display](../src/host/grand.rs) also use safe Rust.

### Desktop host

[src/host](../src/host/mod.rs) contains the controls, piano display, MIDI player and recorder for both systems. Each system supplies the same four modules: `audio`, `canvas`, `midi` and `window`. They are in [src/mac](../src/mac) and [src/win](../src/win).

On x86-64 processors, very small numbers in a decaying string make each calculation much slower. The [program](../src/fpu.rs) sets these numbers to zero on the audio thread. Without this step, the sound breaks up after only a few notes.

### MIDI timing

The host uses [CoreMIDI timestamps](https://developer.apple.com/documentation/coremidi/miditimestamp) and the Core Audio clock. The host puts each live event from the previous interval at the same offset in the next block. This preserves the spacing between notes and can add one buffer of delay.

The host puts older events and events without timestamps at the first available frame in queue order. It limits future timestamps to the end of the block. If the fixed capacity queue overflows, the host stops all sound.

The [file reader](../src/host/player/smf.rs) merges tracks on a worker thread. The [player](../src/host/player.rs) schedules events by audio frame. The user interface prepares the state for a change of position. Atomic pointer exchanges transfer ownership of playback data. The user interface releases the old data.

### Native interfaces

On macOS, only four modules use unsafe Rust. The host needs these interfaces for system calls, Objective-C messages, and access to memory that macOS owns.

| Module | Responsibility | Check before a change |
|---|---|---|
| [window.rs](../src/mac/window.rs) | Register an `NSView` on the main thread. | Check each [Objective-C message](https://developer.apple.com/documentation/objectivec/objc_msgsend) against its argument and return types. |
| [canvas.rs](../src/mac/canvas.rs) | Draw with [Core Graphics](https://developer.apple.com/documentation/coregraphics/cgcontext) and [Core Text](https://developer.apple.com/documentation/coretext/ctlinedraw(_:_:)). | Use the graphics context only during the drawing call. |
| [midi.rs](../src/mac/midi.rs) | Receive [CoreMIDI event lists](https://developer.apple.com/documentation/coremidi/midieventlist) with an [Apple block](https://clang.llvm.org/docs/Block-ABI-Apple.html) without captured data. | Check the packet layout and the alignment of the timestamp. |
| [audio.rs](../src/mac/audio.rs) | Connect the [default output Audio Unit](https://developer.apple.com/library/archive/documentation/MusicAudio/Conceptual/CoreAudioOverview/SystemAudioUnits/SystemAudioUnits.html) to the engine. | Check the stereo buffer size. Give only one callback access to the engine at a time. |

On Windows, the same four modules use unsafe Rust, with [slot.rs](../src/host/slot.rs) and [fpu.rs](../src/fpu.rs) shared by both systems.

| Module | Responsibility | Check before a change |
|---|---|---|
| [window.rs](../src/win/window.rs) | Win32 window, input, file dialog and file drop. | Check each structure against the 64-bit SDK headers. Do not open a dialog during a call to the user interface. |
| [gl.rs](../src/live/gl.rs), [mod.rs](../src/live/mod.rs) | Load OpenGL and draw the piano off screen, on both systems. | One context stays current on the user interface thread until the end. Check each function type against the OpenGL 3.3 specification. |
| [canvas.rs](../src/win/canvas.rs) | Draw with GDI+ into a buffer that the module owns. | Flush GDI+ before direct access to the pixels. |
| [midi.rs](../src/win/midi.rs) | Receive WinMM messages and stamp them with the performance counter. | Close a device only from the user interface thread. |
| [audio.rs](../src/win/audio.rs) | Shared-mode WASAPI on the default output, with a change of device during playback. | Check each COM method slot against the SDK headers. |

### Callback restrictions

- Do not allocate memory or wait for another thread in the audio or MIDI callback.
- Keep file access and the search through previous MIDI events outside the audio callback.
- Keep image data and OpenGL calls on the user interface thread.
- Use the [recording buffer](model.md#capturing-the-live-signal) to transfer audio to the file writer.
- Check the memory layout and lifetime assumptions in the applicable module before you change a native interface.
