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

## Voicing pass after 0.8

The starting point was commit `7103f6c`. No samples or external sound assets were added. Use [the listening study](../README.md#build-and-test) for a repeatable passage. For a comparison with the baseline, use the same score on both engines, set Room to zero, and match RMS over the full 19 seconds before listening. The original 15-second demo is unchanged.

- **Hammer and bass.** Felt relaxes at two rates. Bass pin mobility now accounts for the number of wound wires sharing the load. On MIDI 34–40 at velocity 85, the level change after one second went from roughly −13 to −15 dB to roughly −7 to −10 dB. These are 120 ms windows starting 10 and 1,000 ms after note-on. The close pickup gives less weight to the initial bass attack.
- **Treble.** Plain-wire damping follows the fraction of energy in bending. Front duplex strings and speaking wires share a yielding bearing. The wires in a unison differ in how strongly they vibrate sideways and how slowly that motion decays.
- **Pickups.** The two close microphones share a common arrival time for the broad panel wave. The local paths still have different distances. Internal reflections spread across eight paths below the lid. External Room stays at zero by default.

### Measurements in Strings

Run `cargo run --release --offline --example diagnose`. For each isolated key, sum spectral energy above 1.6 times nominal pitch and divide by total spectral energy. Average ratios in dB across an octave at velocity 85. Windows last 120 ms. The last two columns give the most negative change across individual notes when averaging the channels to mono over 1.12 seconds.

| Range | Upper energy at 10 ms, old → new | Upper energy at 1 s, old → new | Worst mono change before | After |
|---|---:|---:|---:|---:|
| C5–B5 | −13.3 → −13.5 dB | −24.0 → −20.4 dB | −1.2 dB | −1.2 dB |
| C6–B6 | −17.3 → −17.0 dB | −39.1 → −29.6 dB | −5.0 dB | −1.7 dB |
| C7–B7 | −17.5 → −15.3 dB | −52.0 → −32.0 dB | −3.0 dB | −1.0 dB |

At velocity 120, two of the 37 held notes from C4 through C7 rose by 6 dB or more after a dip, down from four. A wider unison tuning experiment raised the count to 16 and was discarded. The final median recovery was 0.1 dB. A smoother decay alone does not prove realism. Listen especially for an overly pure sustained tone and uneven accents in the exposed high keys. No new acoustic reference measurements were made.

### Performance on the development Mac

The release engine rendered one second at 48 kHz in 128-frame blocks with full sustain and Room off. The eight-, twenty- and forty-note cases took 0.294, 0.384 and 0.511 seconds respectively. None exceeded 2.67 ms per block in that run. With all 88 keys struck simultaneously, three of 375 blocks exceeded that budget and the slowest took 4.69 ms. Timing varies with other work on the machine. The silent native callback test passed without a physical MIDI controller attached.
