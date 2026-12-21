# What makes the sound in openPS 0.7

This document records the 0.7 baseline. See [the 0.8 engine and subsequent measurements](model.md#what-changed-after-the-audit) for the implementation that followed.

**Start with how each group of strings drives the bridge and soundboard.** That connection determines both the sound that reaches the microphones and how much energy stays in the strings. It is also where the model loses most of its information about *where* a note was played.

This audit covers the current Rust engine and macOS input path. The listening setup was **Strings, open lid, Room 0%, felt 50%, volume 72%**. All figures below come from offline simulation. No recording was used as a sound source or as a measured target in this audit.

## What is simulated, and why

### [Input](../src/input.rs) and [action](../src/strings.rs)

| Part | What runs | Why it matters |
|---|---|---|
| Touch | Adjustable MIDI curve, register-dependent conversion from velocity to hammer speed | Sets the range from gentle playing to accents. |
| Key | Final travel, cushioned bottom and return impacts | Gives the attack and release a mechanical sound separate from the note. |
| Hammer | Mass, travel after let-off, gravity, rebound and a cutoff on the way back | Sets impact timing and allows repeated contact during a strike. |
| Hammer shank | Two bending resonances feed the contact and case | Changes the force pulse and the short knock. |
| Strike location | Finite, fixed-width contact patch and small height differences between wires | Selects which overtones start strongly and when each wire speaks. |
| Felt | Compression-dependent stiffness, denser inner layer, relaxation per wire, contact only under pressure | Hard hits change tone as well as level. Felt absorbs some rebound energy. |
| Repetition | Strings keep vibrating through the next strike. The action and felt state restart. | A hammer can meet an already moving string. Fast repeats lack some mechanical history. |

### [Strings and tuning](../src/strings.rs)

| Part | What runs | Why it matters |
|---|---|---|
| Scale | 88 keys, 243 wires, estimated lengths, gauges, tensions and effective winding mass in the bass | Sets pitch, resistance to the hammer and register balance. |
| Stretch tuning | A4 at 440 Hz, octaves aligned using different pairs of partials across the keyboard | Keeps stiff-string octaves in tune by ear. |
| Unisons | One, two or three wires per note, with small pitch and stiffness differences | Produces beating, changing tone and a lingering tail. |
| Transverse vibration | Up to 192 vibration patterns per wire through 15 kHz, with stiffness and frequency-dependent losses | Makes overtones slightly sharp and lets each fade at its own speed. |
| Sideways vibration | Second direction of motion for the lowest four partials, with a small pitch split and lower loss | Stores energy that can emerge later in the note. |
| Dynamic tension | Vibration energy updates pitch every 16 frames | Gives stronger blows an initial pitch rise that relaxes. |
| Lengthwise vibration | Products of up to 32 partials drive tension and up to four axial resonances | Adds extra frequencies, especially in loud bass notes. |
| Sympathetic resonance | Shared supports excite other open strings. Unstruck open wires retain up to 12 vertical partials. | Held keys and the sustain pedal change the other notes. |
| Duplex strings | One resonance each for the short front and rear lengths of each wire from D4 up | Adds a high ringing component beyond the speaking length. |

### [Pedals](../src/pedals.rs) and [dampers](../src/strings.rs)

| Part | What runs | Why it matters |
|---|---|---|
| Pedal mechanism | Three moving linkages with inertia, spring return, friction and cushioned stops | Pedal travel takes time and sends a thump into the case. |
| Sustain | Continuous tray motion and handoff between pedal and returning key | Allows partial pedal, overlapping releases and re-pedaling. |
| Damper felt | Smoothed loss by vibration pattern, lift and seating impulses, no dampers from F6 up | Changes release length and color, leaves the top free to ring. |
| Sostenuto | Latches held notes when the pedal crosses its threshold | Sustains selected notes while others stop. |
| Una corda | A switch changes hammer speed and stiffness and skips one wire on multi-wire notes | Changes attack color and the balance of ringing strings. |

### [Coupling](../src/lib.rs), [body](../src/acoustics.rs) and [sound in air](../src/acoustics.rs)

| Part | What runs | Why it matters |
|---|---|---|
| Bridge pins and front bearings | Local movement per note plus shared support motion fed back to the wires | Controls energy transfer between wires and the body. |
| Soundboard | 92 bending modes of a plate with different stiffness along and across the grain, driven through two shared vertical positions | Turns string forces into sound and shapes sustain. |
| Local bridge motion | One broad bridge resonance, four frequency bands and residual loss | Approximates unresolved vibrations and supplies much of the close pickup. |
| Sideways motion and rocking | Three bands each for shear and rocking. Only shear returns motion to the strings through this path. | Gives different directions of force different colors. |
| Iron frame | Two resonance bands driven at the front bearings | Returns vibration to strings and radiates a short metallic component. |
| Case and keybed | 32 resonances driven at different positions by keys, shanks and pedals | Gives impacts a common wooden body and a sense of location. |
| Ribs and rim | Eight delayed, frequency-dependent paths on the outgoing sound | Spreads the panel sound in time without changing string decay directly. |
| Air and pickups | Filtered panel velocity and acceleration, propagation delays, stereo spacing and crossfeed | Player, Strings and Hall hear different balances and arrival times. |
| Lid | Frequency-dependent shielding, frame attenuation and a moving reflection path | Changes brightness and interference. Much of Strings is inside the lid. |
| Room | Six reflecting surfaces and a 16-line decaying field, bypassed at zero after fade-out | Adds external reflections only when enabled. The lid and piano body remain audible at zero. |

The [output stage](../src/lib.rs) applies volume and gradually limits peaks above 0.70 full scale. The solver also limits contact work, retires damped strings and clears very quiet idle tails. These are numerical and playback controls. The [model notes](model.md) give the equations and estimated parameters.

## What the offline checks found

**Sustain can disappear and return.** I held each note from C4 through C7 for five seconds at velocity 120 with pedals up. In **14 of 37 notes**, the level rose by at least 6 dB from an earlier low after the first half-second. Temporarily matching the unison wires' pitch and associated stiffness reduced that count to **2**. Disabling sideways motion alone left **16**. The test compares nonoverlapping 100 ms stereo RMS windows. The 6 dB cutoff is a diagnostic choice.

| Held G5, stereo RMS in dBFS | 0–0.2 s | 1–1.2 s | 2–2.2 s | 3–3.2 s | 4–4.2 s |
|---|---:|---:|---:|---:|---:|
| Current model | −20.0 | −31.6 | −55.1 | −54.3 | −46.4 |
| Matched unisons, diagnostic only | −20.0 | −29.7 | −45.8 | −46.2 | −48.1 |

Real pianos also exhibit [beating and two-stage decay](https://doi.org/10.1121/1.381677). Cancellation can make the note sound briefly spent while the wires still hold energy. Compare the depth and timing of these dips with an acoustic CFX before changing overall damping or narrowing unisons.

**Hard accents still get louder.** From velocity 90 to 127, the first 40 ms rose by 8.6 dB on C4, 8.8 dB on A4 and 8.7 dB on C6. In a separate sweep of all 88 keys, the output limiter engaged only below F2 during the first 125 ms. Chords and the player's actual MIDI velocity distribution remain untested.

**A different ceiling affects pitch.** The energy-based pitch correction is capped at about 3.46 cents before scaling for stiffness. At velocities 45, 90, 110, 120 and 127, respectively, **0, 0, 38, 58 and 68** keys reached it on at least one wire in that sweep. It acts even on isolated strikes. Check pitch trajectories before changing the bound. It does not cap volume.

**Which paths most change the recorded waveform?** I removed one path at a time in a temporary build, keeping hammer contact active. Each cell is the median stereo difference relative to the full signal, in dB. Closer to zero means greater waveform change. Phase shifts count, so these numbers cannot tell us perceived loudness, preference or realism.

| Path removed | 0–40 ms | 40–300 ms | 1–1.2 s |
|---|---:|---:|---:|
| Local bridge term in Strings pickup | −3.9 | −3.8 | −3.8 |
| Rib and rim radiation | −11.4 | −7.7 | −7.9 |
| Action feed into case and board | −11.6 | −34.4 | −95.3 |
| Close lid reflection | −17.7 | −16.8 | −17.1 |
| Dynamic pitch correction | −28.5 | −13.1 | −6.3 |
| Axial rocking radiation | −33.9 | −33.8 | −49.5 |
| Both duplex lengths | −48.0 | −46.6 | −53.6 |

Each comparison used 27 isolated strikes at MIDI notes 33, 48, 60, 69, 74, 79, 84, 93 and 100, each at velocities 45, 90 and 120. The metric was `20 log10(RMS(full − variant) / RMS(full))`. The action difference in the attack was −7.0 dB on the top three tested keys versus −15.6 dB on the bottom two. The treble attack warrants a separate check of mechanical sound.

## What to add or refine, in priority order

1. **Give each region of the bridge its own response.** Map the bass and long bridges to several locations, return the local board motion to each wire, and let ribs affect that motion as well as radiation. This could change body, sustain and note-to-note character together. [Yamaha changed the CFX crown, ribs and mid-treble bridge](https://sg.yamaha.com/en/news/2022/20220302-cfx-yamaha-concert-grand-piano.html). [Soundboard research](https://arxiv.org/abs/1305.3057) shows how high frequencies can localize between ribs. The latter measurements used an upright, so its frequencies should not be transplanted.
2. **Calibrate unisons and the two vibration directions together.** Fit pitch splits, losses and direction-dependent supports to individual partials over time. Extend sideways vibration above four partials where it improves a measured mismatch. [Weinreich's experiments](https://doi.org/10.1121/1.381677) and a [CFX modeling preprint](https://doi.org/10.21203/rs.3.rs-9307819/v1) point to the importance of support geometry and tuning for the tail.
3. **Separate hammer tone from action knock.** Test a contact patch that grows under load, individual felt grooves and multiple relaxation times. Compare soft and hard contact durations, early overtone levels and pitch movement separately from keybed sound. [Hammer measurements](https://pubmed.ncbi.nlm.nih.gov/23556611/) also implicate shank bending and waves returning from the front support. Both already have approximations here.
4. **Model what happens between strikes.** Keep hammer, backcheck and repetition-lever state across fast repeats. Preserve [MIDI timing](../src/mac/midi.rs) and [release velocity](../src/input.rs) when available. Events currently enter at buffer boundaries and every key returns at 0.23 m/s. [Listeners can distinguish finger and key impacts at equal hammer speed](https://pubmed.ncbi.nlm.nih.gov/25373983/). Ordinary note-on data cannot recover the preceding finger motion reliably.
5. **Let dampers actually touch moving wires.** Add a moving damper mass and compressible felt that can lose contact. [Measured half-pedaled notes](https://research.spa.aalto.fi/publications/papers/jasael-part-pedaling/) pass through free vibration, contact and a quieter free tail. This matters most for releases, half pedal and bass.
6. **Refine close radiation and upper-string ringing.** Test local panel radiation, under-lid reflections and diffraction with the room off. Check front and rear duplex lengths and losses separately. [Microphone measurements](https://www.dpamicrophones.com/mic-university/background-knowledge/piano-sound-fields-and-miking-implications/) show strong position dependence. [Listening tests](https://pubmed.ncbi.nlm.nih.gov/22280708/) found front duplex muting especially audible, so the small aggregate result above deserves a key-by-key check.

**Lower priority for the current symptoms.** Full air loading, detailed frame and floor coupling, winding geometry, continuous soft-pedal travel and two-way axial feedback remain approximations or omissions. [Listening research on axial vibration](https://pubmed.ncbi.nlm.nih.gov/20815427/) gives it stronger priority in the bass. I would keep the room off and compare one change at a time against the same acoustic CFX, with matched microphone positions, controlled strikes, long holds, repeated notes and blind listening.
