# Progress and listening notes

The goal is a playable acoustic concert grand made entirely with physical modeling. The reference is a Yamaha CFX. The current deliverable is the macOS standalone app. The Rust engine also renders offline. DAW integration and Windows and Linux hosts are still open.

## What changed

- **Early builds** established keyboard, mouse and MIDI play. The player heard excessive brightness, a plucked attack and a honky-tonk quality. A MIDI velocity curve helped adapt touch to different keyboards.
- **0.4–0.6** explored bass impact, felt response, treble partials, pedal motion and microphone placement. Strings became the preferred listening position. Room stays at zero for comparisons. The [research and calibration notes](model.md) include the acoustic recording references and measurements.
- **0.7** expanded the hard end of the velocity range. The [simulation audit](audit.md) isolated signal paths and identified deep cancellations during sustained notes.
- **0.8** added eight bridge locations, 268 plate modes, pressure-dependent felt contact, action recovery between strikes, moving dampers, MIDI release velocity, packet timing and pressure feedback under the lid. Large volume rebounds fell from 14 to 4 in the 37-note hold test. This measures consistency, not perceptual realism.

## Next listening session

Use the [build and diagnostic commands](../README.md#build-and-test). Keep Strings, open lid, default felt and Room at zero. Compare the same passages at matched levels.

1. Repeat F5, G5 and C6 softly and forcefully. Listen for a sharp mechanical attack, excessive purity in the upper notes and inconsistent accents.
2. Hold A4 and G5 for five seconds. Listen for a gap between the initial sound and tail. Try the same notes under a sustained bass chord.
3. Release chords slowly and quickly, then try half pedal. The native callback passed a silent check, but no physical MIDI keyboard was connected for the 0.8 verification.
4. Compare with independent acoustic CFX recordings. Hammer parameters, bridge response and microphone geometry remain estimates. The treble still sounds synthetic in exposed passages.

The 0.8 offline suite passed 56 tests. An extreme simultaneous 88-key attack could exceed a 128-frame audio deadline. Profile this before targeting smaller buffers. See [real-time checks](model.md#real-time-checks).
