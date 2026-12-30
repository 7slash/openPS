# Progress and listening notes

The goal is a playable acoustic concert grand made entirely with physical modeling. The reference is a Yamaha CFX. The current deliverables are the standalone apps for macOS and Windows. The Rust engine also renders offline. DAW integration and a Linux host are still open.

## What changed

- **Early builds** established keyboard, mouse and MIDI play. The player heard excessive brightness, a plucked attack and a honky-tonk quality. A MIDI velocity curve helped adapt touch to different keyboards.
- **0.4–0.6** explored bass impact, felt response, treble partials, pedal motion and microphone placement. Strings became the preferred listening position. Room stays at zero for comparisons. The [research and calibration notes](model.md) include the acoustic recording references and measurements.
- **0.7** expanded the hard end of the velocity range. The [simulation audit](audit.md) isolated signal paths and identified deep cancellations during sustained notes.
- **0.8** added eight bridge locations, 268 plate modes, pressure-dependent felt contact, action recovery between strikes, moving dampers, MIDI release velocity, packet timing and pressure feedback under the lid. Large volume rebounds fell from 14 to 4 in the 37-note hold test. This measures consistency, not perceptual realism.

## Playing single notes above middle C

The [single-key study](../README.md#build-and-test) lets you judge the edge of one strike in a quiet room. The starting point was `affb142`. On the revised instrument (`a6e0b4e`), the [isolated-note checks](model.md#single-notes-at-the-bench) show a softer attack in the upper middle register, with more brightness available as touch increases. The change is most apparent around G4 through E5. The bass hammer and bridge settings stay in place. The shared board and sympathetically ringing strings still change a low chord slightly.

The listening comparison used the [Iowa acoustic piano recordings](https://theremin.music.uiowa.edu/MISpiano.html) and a previously paired digital take. The C5–C6 examples still have a steadier, longer early ring than the acoustic instrument. The references differ in touch, voicing and listening position. Matching their decay exactly would be a poor reason to shorten the treble across the scale.

The Mac passed 101 offline tests in both test and release profiles, followed by the separate silent native audio, MIDI and recording check. No external MIDI keyboard was connected. In three timing runs at 48 kHz with 128-frame blocks, both Player and Strings met every deadline at 8, 20 and 40 simultaneous strikes with sustain down. Pressing all 88 keys at once missed 3–5 deadlines per 375 blocks.

## Next listening session

Use the [build and diagnostic commands](../README.md#build-and-test). For live playing, start in Player with an open lid and 100% harder felt. Alternate between Room off and 38%. Play a low major chord starting on A1, then transpose it a semitone at a time through E2. Listen for the relation between the first strike and the sound that follows. For the earlier close comparison use Strings, balanced felt, open lid and Room at zero.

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

## December Light listening pass

The engine comparison starts at `ab80ace` and ends at `f3e23b6`. The [model notes](model.md) describe the changes to hammer compression, key flexure, string vibration, the board between the ribs and damper contact. All performances use the live engine. The WAV writer only converts the output to 16-bit stereo PCM.

### What to listen for

- **Solo.** Render [December Light](../src/offline/concert.rs) with `--concert solo.wav`. Listen to the exposed opening, then the left hand under the melody. The loud section begins around 17 seconds. The soft pedal changes the character of the return around 24 seconds. The final chord rings into a pedal lift at 35.34 seconds. Use `--concert dry.wav 0` for the same performance with the room switched off. Both use Player at 92% volume.
- **Close comparison.** Render `--study study.wav` on both revisions. Choose Strings and set Room to zero. Match stereo RMS over each full 19-second take with one constant gain per take. Listen to the changing colour on F5, the bass under the run at 3.2 seconds, then the rolled chords. The study has the same notes, release velocities, timings and pedals on both engines.
- **Remaining limits.** Some exposed high notes still have a glassy, almost pure tail. The physical dimensions and contact parameters are estimates. These checks measure the behavior of the model. No individual acoustic piano was measured for this pass.

### Repeatable checks

In Strings with Room at zero, the worst step between neighboring notes from C5 to C7 at velocity 75 fell from 4.3 to 2.9 dB. Over the same range the largest spread within six consecutive keys fell from 5.6 to 4.7 dB. At velocity 35 that six-key spread was nearly unchanged at 6.0 and 6.1 dB. Each note started from silence and the comparison uses mean square pressure in both channels from 10 to 115 ms. The [treble run test](../tests/piano.rs) checks for broad dips that a single adjacent step can miss.

In the [offline diagnostics](../examples/diagnose.rs), zero of 37 keys held at velocity 120 regained 6 dB after a dip, down from two. The median rise increased from 0.1 to 0.4 dB. At velocity 85, the energy above 1.6 times nominal pitch in C5–B5 at one second rose from −20.4 to −16.9 dB relative to the total. In C6–B6 it changed by only 0.1 dB. The largest mono loss in C6–B6 increased from 1.7 to 2.6 dB. These are trade-offs to check on speakers as well as headphones.

Three release runs of the [timing example](../examples/timing.rs) on the development Mac stayed inside 2.67 ms per 128-frame block at 8, 20 and 40 simultaneous notes. With all 88 notes struck together, three of 375 blocks ran late in each run. The slowest block began 2.67 ms into the attack and took 4.61–4.69 ms. This measures rendering alone. The silent macOS callback test passed with no physical MIDI inputs connected.

## December Light, soundboard and action revision

Compare the sound at `bd3ffa4` with `86187d6`. The same performance and controls drive both engines. For the solo use `--concert open.wav` and `--concert closed.wav 68 0`. For the close position use `--study study.wav` with Room at zero. Match stereo RMS over each take with one gain per file. Listen first to the pickup and the arrival of the bass, then to the wider chords from 0:17 and the soft pedal at 0:24. The [model notes](model.md) describe the estimated parameters.

The soundboard sums radiation from different parts of the moving plate with their own signs and travel times. An impact on the keybed, a local bridge patch and the broad panel excite different paths at the ribs. The hammer has a lighter middle register and a fast relaxation at each felt groove. The unison and duplex wires share the displacement of the bridge pins. A wider unison by itself caused six of 37 held notes to rise by at least 6 dB after a dip in a trial. A yielding support and tighter high treble spacing brought that count back to zero.

### Results and trade-offs

The [diagnostic](../examples/diagnose.rs) uses 100 ms level windows for the held-note check. At velocity 120, C4 through C7, the median recovery was 0.6 dB, up from 0.4 dB. Neither finished version had a recovery of 6 dB or more. At velocity 85, G5 fell 15.0 dB in the first second, compared with 12.1 dB previously. At two seconds it was down 23.0 dB, compared with 23.6 dB. The early change is audible even though the later levels are close.

In Strings, mean energy above 1.6 times nominal pitch at one second increased from −7.9 to −7.4 dB relative to total energy in C4–B4. In C5–B5 it decreased from −16.9 to −18.4 dB. The worst loss to mono for C6–B6 improved from 2.6 to 2.2 dB, while C3–B3 went from 1.3 to 2.3 dB. Some high notes still have a glassy tail. These are controlled comparisons within the model. No new acoustic CFX measurements were made.

### Real-time cost

The [release timing test](../examples/timing.rs) uses 128 frames at 48 kHz, a 2.67 ms budget, sustain down and Room off. Across three one-second runs, no blocks ran late at eight or twenty notes. One block out of 1,125 ran late at forty simultaneous notes. With all 88 notes struck together, three blocks out of 375 ran late in each run. The longest took 4.38 ms. The silent macOS host check passed with no MIDI hardware connected. These tests leave live playing on a physical controller unverified.

## Playing and recording the attack

The comparison here starts at `1f4a03e` and ends at `e15f97f`. The first test uses the app defaults with a linear controller curve. Repeat middle C at velocities 53, 82 and 105 with the pedal up. Follow with a run to C5, a bass octave and finally a chord with sustain. Try both lid positions. [Record a take](../README.md#record-a-take) for comparison using the same piano output you hear while playing.

The earlier model sent the rapid part of the string reaction almost directly into the hammer rail. The revised joint transmits it through two yielding stages. The surface fibres take load progressively, and the pressure from a bridge patch spreads across the panel between ribs. Each strip and the rest of the panel use the same time origin. Below the midpoint of the felt control, a thicker yielding layer helps avoid a sharp pulse when the hammer reaches its dense backing. On the short treble strings the thinner, firmer crowns preserve more of the fundamental in quiet playing.

### What changed in the signal

Across 31 notes from C3 through F♯5 at velocity 82, the [median energy fraction from 3.5 to 8 kHz](model.md#pressure-across-the-ribs-and-the-first-32-ms) fell by 7.7 dB during the first 32 ms. Median level from 80 to 180 ms fell by 0.4 dB. In the five-second hold test, zero of 37 notes recovered by 6 dB or more after a dip. Median recovery was 0.5 dB. The high register still varies with touch. On the softest felt setting at velocity 22 there was a 7.4 dB spread within a six-key run in the treble.

The new host test feeds a note, pedal, release and re-strike through the MIDI queue and compares each sample with the same events rendered directly. Both match with a linear controller curve and identical event times. Real controllers, the physical action, monitoring latency and differences in speaker response can still change the impression at the keyboard. There was no physical MIDI device connected for this pass.

### Recording and timing

On the development Mac, the app recorded two injected MIDI performances through Core Audio with 512-frame buffers, silencing the output after capture. The exposed notes and phrase used 1,532 callbacks. A second run of overlapping chords and pedal changes used 1,235. All completed within their render budgets. The slowest render plus capture took 7.96 ms of 10.67 ms. The writer runs separately.

The independent [128-frame timing test](../examples/timing.rs) used three runs with 1,125 blocks per chord size. Eight and forty simultaneous notes had no overruns. Twenty notes had four late blocks in one run. All 88 notes struck at once had ten late blocks across the three runs. These short measurements are sensitive to system load. They cannot guarantee glitch-free audio on other devices or at smaller buffer sizes.

## Player position and the repeating knock

A simultaneous digital piano recording and an openPS take made it possible to compare the same strikes at the same playing intensity. The openPS recording used Player, balanced felt and Room at 38%. Matching the exposed attacks to the simulator confirmed a closed lid early and an open lid for the later rapid repeats. The original take contains audio only. Reconstructing thirteen upper notes from the earlier section and rendering them with `9d784f2` gave a stereo waveform correlation of 0.9997 over 7.56 seconds. The releases are estimates. The comparison keeps overlapping notes and their natural timing.

### What caused the tick

Listening to separate simulated contributions revealed a short, nearly fixed-pitch sound on different keys. Loading of the rear rail by the hammer mechanism accounted for most of it. Key stops and returning keys contributed smaller knocks. Subtracting a second render with only the rear rail drive disabled isolated its contribution. At fixed gain that signal fell by 18.9 dB RMS across a 3.8-second excerpt. This is a change in the rail alone, separate from the low-band share of the complete sound. The [new paths for the action and iron frame](model.md#action-balance-at-the-player) reduce the low thump at the bench without changing hammer contact or the velocity curve. During the exposed treble run, the median share of energy between 65 and 400 Hz in the first 39 ms fell from 38% to about 1.5%. The digital piano measured about 1.8%. That band includes everything in that frequency range. It cannot isolate key noise in a bass chord.

A separate rim arrival at Player reduces cancellations with the lid image. Across 88 keys at velocity 70 and Room at 38%, the largest adjacent level change with the lid open went from 8.28 to 5.59 dB over 10–100 ms. With the lid closed the largest step fell from 4.99 to 4.53 dB, although the RMS step rose from 1.58 to 1.75 dB. Several exposed high notes still ring longer than on this digital piano. The difference is especially audible at the end of the run. The reference is a single digital instrument with a separate recording path. Its decay is not a measurement of an acoustic CFX.

### Live recording check

The host test compares the full recorded signal with direct rendering through a pickup switch and a lid change. A separate local run sent injected MIDI through the live callback and saved 1,161,482 stereo frames. It included the reconstructed notes, repeated strikes, overlapping chords and pedal changes. Every 24-bit sample agreed with direct rendering to within half a quantization step. The test silenced the output after capture. It used no physical MIDI keyboard.

On the development Mac, all 2,269 callbacks finished within budget with blocks up to 512 frames. The mean was 3.13 ms and the longest was 6.04 ms. In three separate 128-frame timing runs at Strings with Room off, there were no missed deadlines for 8, 20 or 40 simultaneous notes. A simultaneous 88-key strike exceeded the 2.67 ms budget on 9 of 1,125 blocks. Hardware and background load affect these figures.


## Playing from the bench

The app now starts at the Player position with the firmest felt setting. The control still covers its original range. The [bass bridge adjustment and short-string measurements](model.md#balance-at-the-wound-bass-break) separate the effect of this preference from changes in the physical model. A particularly soft six-key run in Strings ruled out moving the whole upper strike line toward the capo.

The [piano view](../README.md#piano-artwork) now shows the same grand with the lid shut, on the short prop or fully open. Both keyboards show held notes. Visible sections of the corresponding strings light up when the lid is raised.

With Player, open lid, Room at 38% and hardest felt, a release timing run met all 375 block deadlines for each of the 8-, 20- and 40-note chords. Three blocks ran late in the simultaneous 88-key stress test. The native silent callback test recorded 9,216 frames. No physical MIDI device was connected for the test.

## Four pianos and a live view

The app now has a Steinway D-274, a Yamaha CFX, a Fazioli F278 and a Bösendorfer 290 Imperial with 97 keys. Held strings answer other notes through the bridge. The rendered pictures are gone. The app draws 3D models with OpenGL, from the same three cameras.

On a Windows 11 laptop with a Radeon RX 7600S, 136 tests passed. A picture 1300 pixels wide took 7 to 11 ms. The macOS version compiles, but the live view has not run on a Mac yet.
