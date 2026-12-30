# Physical model

[openPS](../README.md) · [Solver](#what-the-solver-computes) · [Measurements](#how-to-read-the-measurements) · [Recording](#capturing-the-live-signal) · [Limits](#how-to-judge-progress)

openPS calculates the sound of an 88-key concert grand. The reference instrument is the 2022 Yamaha CFX. It is 2.75 m long and 1.60 m wide. It has a European spruce soundboard, a maple bridge, walnut and felt hammers, and three pedals.

Yamaha gives the instrument data in its [construction overview](https://usa.yamaha.com/musical-instruments/pianos/products/grand-pianos/cfx-02/index.html) and [launch specifications](https://www.yamaha.com/ja/news_release/2022/22030201/). The model uses estimates for dimensions and properties that these documents do not specify. It does not contain a complete factory scale, recorded notes, or impulse responses.

## Simulation plan

The same engine calculates live and offline sound at 48 kHz. One frame contains one sample for each stereo channel.

| Part | Model | Data necessary for a more accurate model |
|---|---|---|
| Action | Key travel, stops, hammer flight, shank flexure, backcheck, repetition lever, and jack | Lever ratios, friction, and finger motion before let-off |
| Hammer felt | Variable contact area, compression, relaxation, grooves, and common support | Force history and wear for each hammer |
| Strings | Wound bass wires, plain steel wires, stretch tuning, and vibration in three directions | Lengths, diameters, winding, tension, and losses for each wire |
| Pedals and dampers | Linkage motion, intermittent contact, partial sustain, sostenuto, and hammer shift | Felt properties, clearances, and latch geometry |
| Structure | Two bridges, soundboard, ribs, frame, case, and keybed | Bridge mobility, initial stress, posts, and floor coupling |
| Air | Air pressure under the lid, reflections, three receiver pairs, and optional room | Directional radiation, diffraction, and receiver response |

## Physical references

- [Chaigne & Askenfelt, numerical model of a struck piano string](https://doi.org/10.1121/1.408459) for the variables involved in hammer contact and force at the bridge.
- [Chabassier, Chaigne & Joly, modeling and simulation of a grand piano](https://pubmed.ncbi.nlm.nih.gov/23862839/) for the coupling between physical subsystems.
- [Ege & Boutillon, reduced soundboard models](https://arxiv.org/abs/1305.3057) for the importance of mobility and radiation.
- [Weinreich, coupled motion of piano strings](https://www.speech.kth.se/music/5_lectures/weinreic/motion.html) for unisons, polarization and aftersound.
- [Bank & Sujbert, longitudinal string vibrations](https://doi.org/10.1121/1.1868212) for the relationship between transverse motion and extra partials.

## What changed in version 0.8

In openPS 0.7, some notes became quiet and then grew louder again while the player held the key down. The [review of the version 0.7 sound model](audit.md) measured this effect by holding each key from C4 to C7 for five seconds. In 14 of the 37 notes, the level rose by at least 6 dB after an initial decrease.

The review also examined how vibration travels from the strings to the soundboard. In version 0.7, all the strings transferred their vertical forces to the soundboard through only two points. This made it difficult to reproduce differences between notes at different positions along a bridge.

Version 0.8 uses eight points across the two bridges. It also changes how the wires vibrate together and how the soundboard radiates sound. The hammer contact area now increases with pressure. The action continues to move between rapid strikes. Each damper can lose contact with an individual wire.

When the developers [repeated the five-second test](#touch-and-sustain-in-strings) with version 0.8, only 4 of the 37 notes showed the same increase.

## What the solver computes

A key moves the hammer. The hammer compresses the felt against one or more wires. The wires apply forces to the bridge and the front support. The supports move and change the motion of the wires.

The soundboard moves air under the lid. The air pressure also applies force to the soundboard. The receivers combine sound from the board, frame, and action. External room reflections change only the output.

### Key velocity and hammer speed

The solver normalizes the velocity after the input curve. The result is a value `u` from 0 to 1. The [action model](../src/strings.rs) calculates the reference speed `v` near let-off in m/s.

| MIDI note | Reference speed |
|---|---|
| 21–39 | `0.24 + 4.9u^1.55 + 0.88u⁵` |
| 40–59 | Linear interpolation between the two speed curves by note number |
| 60–108 | `0.24 + 3.6u^1.62 + 2.94u^5.8` |

The solver applies the [register adjustment](#touch-across-the-keyboard) before the mass correction. For a lighter hammer, `r` is the ratio of effective mass to reference mass. The speed multiplier is `1 + (1/√r − 1)(1 − u²)`. This correction approximately preserves the energy of a soft strike. At maximum velocity, the multiplier is 1.

The upper reference curve reaches 6.78 m/s. [Goebl, Bresin and Galembo](https://iwk.mdw.ac.at/goebl/papers/Goebl-Bresin-Galembo_JASA2005_PianoAction.pdf) report a speed of 6.8 m/s for a struck touch. The curve between these limits is an estimate. The soft pedal decreases the final speed.

### Hammer flight and repetition

At let-off, the action releases the hammer. Gravity and the contact forces then change its speed. For a hard strike, the key can reach its stop several milliseconds before the hammer touches the wires. For a soft strike, the hammer can touch the wires first.

The backcheck catches the hammer approximately 15 mm from the wires. This distance comes from a [regulation manual](https://kawaius.com/wp-content/uploads/2019/04/Kawai-Grand-Piano-Regulation-Manual.pdf#page=20). A spring supports the roller as the key rises. The jack resets before the key completes its return. An earlier strike causes a short delay.

A repeated strike preserves wire motion. If the action still moves, the model also keeps the shank, felt, and keybed states. The hammer starts clear of the nearest wire to prevent initial compression.

The shank has two bending modes. A mode is a pattern of vibration with its own frequency and loss. The reference frequencies are 250 and 650 Hz. They change in inverse proportion to the square root of hammer mass. See [Askenfelt and Jansson’s hammer motion measurements](https://www.speech.kth.se/qpsr/1991/1991_32_4_019-034.pdf).

Both modes change the position, velocity, and effective inverse mass at contact. Both receive the impulse after the solver limits the work. Their restoring accelerations and the filtered contact force contribute to the [impact sound](https://www.sciencedirect.com/science/article/pii/S0003682X0600137X).

### Keys and keybed

MIDI does not give the finger motion before let-off. A delayed force at the key stop represents finger momentum. Two relaxation stages distribute the reaction in time.

Each wooden key can bend independently. [Askenfelt’s transient measurements](https://www.speech.kth.se/qpsr/1993/1993_34_4_015-022.pdf) give a basis for modes near 290, 445, and 914 Hz. The model estimates two higher modes, the effect of balance weights, and the shorter lever of a raised key. The finger excites the two lowest modes. The stop and catch apply force at different points.

The front rail receives the full force from the key stops. The rear rail transfers 54% of its estimated load through the brackets. The shank and its mount respond to 13% and 15% of their remaining load differences per frame, respectively. The difference produces a short pulse.

The keybed has 14 mode orders along the keyboard and five from front to rear. The receivers use the panel and front edge of this plate. This sound does not change string motion. See [Askenfelt’s observations](https://www.speech.kth.se/qpsr/1993/1993_34_4_015-022.pdf) for the distinction between structural vibration and string vibration.

### Hammer contact

The contact area increases with compression. For a 10 g hammer, two Gaussian profiles have standard deviations of 1.6 and 4 mm. The widths change in proportion to the square root of the mass. The solver interpolates between the profiles with a delay of one frame.

From MIDI 38 to 56, the initial mass ratio decreases to 0.81. The width multiplier increases to 1.12. Both return to 1 from MIDI 75 to 92. The strike position moves up to 8% farther from the front support. The [middle register correction](#single-notes-at-the-bench) then changes the hammer properties.

The solver uses the same contact profile for displacement, velocity, inverse mass, and impulse. It calculates compression `x` in millimeters from the relative positions of the hammer and wire. The elastic force for one wire is

```text
F(x) = ax²/(x + d) + bx² + cx³ + ex⁴ + k max(0, x − h)³
```

The depth `d` controls the initial resistance of the surface fibers. The dense layer starts to carry load at depth `h`. Its force and first derivative are zero at this depth. For wound strings, `h` is approximately 0.76 to 0.94 mm. A gradual change at the first plain wire prevents a sudden change in response.

The coefficients are estimates. See [Stulov’s felt experiments](https://doi.org/10.1121/1.411912) and the [relation between force and playing dynamics](https://www.acs.psu.edu/drussell/Piano/Dynamics.html).

### Felt relaxation

Each wire has a separate contact history. Two exponential averages track compression. The solver subtracts 25% of the fast average and 22% of the slow average from the elastic force. The time constants are 55 to 270 µs for the crown and 0.94 ms for the deeper layer. The felt can push a wire but cannot pull it.

A third term represents rapid compression of the surface fibers. Its input is `x³/(x + 0.145)²` minus the exponential average of that quantity over 37 µs. At constant depth, the term decreases to zero.

At balanced felt, the maximum coefficient at low speed is 5.4 N·s/m for the group. The stiffness multiplier is `s`. The model uses the following factors.

| Quantity | Value |
|---|---|
| Loft `L` | `max(0, 1 − √s)` |
| Rapid compression multiplier | `0.25 + 0.75√s − 0.60L` |
| Depth multiplier below balanced felt | `1 + 1.45L` |
| Surface multiplier below balanced felt | `0.76 + 0.24√s − 0.25L` |

The rapid term increases from MIDI 46 to 70 and decreases from 84 to 96. The [upper-middle voicing](#single-notes-at-the-bench) decreases it further. The area still depends on the actual indentation of the crown.

A simultaneous Newton calculation uses the force and its derivative. It includes hammer inertia and a common pad under the grooves. The pad responds to the total load. Part of its response relaxes in approximately 0.22 ms. Each wire can lose contact independently because the wire heights differ.

The solver limits the work of the impulse to the energy that the felt absorbed. The soft pedal moves the hammer clear of one wire on keys with multiple wires. It also changes the effective stiffness.

### Hammer calibration

At 86% of the depth to the dense layer, the middle hammers use the following force distribution.

| Term | Fraction |
|---|---:|
| Quadratic | 20% |
| Cubic | 70% |
| Original combination of cubic and fourth order terms | 10% |

Before the middle register correction, polynomial stiffness increases by up to 8%. The deep layer can have up to 72% less additional stiffness. This limits a second force peak when vibration returns from the front support. See the [variable compression exponent](https://www.acs.psu.edu/drussell/Piano/NonlinearHammer.html) and [Stulov’s measurements](https://doi.org/10.1121/1.411912).

For middle C, velocities of 45, 75, and 120 gave force durations of approximately 2.4, 2.1, and 1.8 ms, respectively. The interval includes brief separations and excludes forces below 0.1% of the peak. [Askenfelt and Jansson](https://www.speech.kth.se/music/5_lectures/askenflt/stricont.html) describe the effect of strike strength and register on contact time.

From MIDI 67 to 88, the model cancels an increasing fraction of the stiffness reduction for soft felt. This fraction increases linearly from zero to one half. It then stays constant. Balanced and hard felt keep the full multiplier. The outer layer becomes stiffer near C6 to prevent loss of the fundamental during long contact.

At `a6e0b4e`, the largest six-key level range was 5.8 dB with balanced felt and 7.7 dB with minimum felt. The check used MIDI 78–96, velocity 22, **Strings**, and the interval from 10 to 115 ms. These values describe signal level only.

### Strings and tension

The model has 8 keys with one wire, 5 with two wires, and 75 with three wires. Each of the 243 wires has an independent state. A unison is the group of wires for one note.

The key numbers follow section 3 of [Tominaga and Sato’s Yamaha CFX preprint](https://doi.org/10.21203/rs.3.rs-9307819/v1). MIDI 21 is A0 and MIDI 69 is A4 in openPS. The paper uses different octave labels. Tables 1 and 2 give selected lengths, core diameters, and hammer masses.

| Symbol | Quantity |
|---|---|
| `T` | Tension |
| `L` | Speaking length between supports |
| `E` | Young's modulus |
| `I` | Second moment of area |
| `μ` | Mass per unit length, including the winding |
| `f` | Fundamental frequency |
| `n` | Mode number |

```text
Stiffness factor      B = π²EI / (TL²)
Mode frequency        fₙ = n f √((1 + Bn²) / (1 + B))
Tension               T = μ(2Lf)² − π²EI/L²
```

For the first 20 keys, the target frequency and estimated tension give the mass per unit length. From F2 up, wire density and diameter give this mass. Five iterations adjust tension and octave stretch together. Small changes in tension set the pitch differences within each unison at constant linear density.

### Tuning

From D4 up, every fundamental follows equal temperament from A4. The standard value is 440 Hz. Below D4 the fundamentals fall gradually, by 9 cents at A0. The ear takes the pitch of a bass note from its upper partials, which stiffness raises. The treble has no stretch. A stretched scale follows the inharmonic partials, but its top octaves sounded sharp.

The host can set A4 from 400 Hz to 480 Hz. It calculates a complete set of strings outside the audio thread and exchanges it between two audio blocks. The new strings continue the motion of the old ones. Thus, a held note glides to its new pitch.

The maximum separation of the outer fundamentals increases from approximately 0.12 Hz to 0.31 Hz in the middle register. It decreases again by MIDI 91. Each three-wire group has an asymmetric pitch distribution and its own limit. Coupling can change the frequencies that the receivers detect.

See [Shah and Välimäki’s study of treble tuning](https://doi.org/10.3390/app10061983) and the [procedure for octave tuning](https://my.ptg.org/ptgeducation/beginner/checklist/basic-tuning-skills-checklist).

### Brilliance

Three shelves in [voicing.rs](../src/voicing.rs) follow the radiation model at all listening positions: +1.5 dB below 150 Hz, +5.5 dB above 5 kHz, and a presence range above 1 kHz. **Hammer felt** controls this range from 0 dB to +8 dB. At **Balanced**, it is approximately +6 dB.

At the **Player** position, a fourth shelf adds 5 dB above 400 Hz to the difference of the two channels. This makes the middle and the treble wider. The sum of the channels does not change.

### Calibration against a real grand

The first version of the model used estimates for the hammers and the losses. They are now fitted to recorded single notes of a real concert piano: the [Salamander Grand Piano V3](https://archive.org/details/SalamanderGrandPianoV3) by Alexander Holm, a Yamaha C5, CC BY 3.0. The comparison used 30 notes from A0 to C8 at four velocities. openPS contains no part of these recordings. They only supplied levels and decay rates.

The CFX is longer than a C5. Thus, the target had 1.5 dB more bass and 1.5 to 4 dB more level above 2 kHz than the recordings. The recorded level at each velocity is not a calibrated value.

| Quantity | Change |
|---|---|
| Hammer stiffness | Factors 0.5 at A0, 1.8 at E2, 2.6 at E3, 4.5 at E4, 3.3 at E5, and 1 from E6. The loose outer felt gets only the fifth root of this factor, so that soft blows stay mellow |
| Dense felt core in the bass | 27% of its previous stiffness |
| Loss of the upper partials, plain wires | `upper_loss` in [strings.rs](../src/strings.rs), from 0.00008 to 0.0075 per second and hertz above the fundamental |
| Loss of the short treble wires | `end_loss`, 1.4 per second at C6 to 5 per second at C8. Before, the top octaves continued to sound for much longer than real strings |
| Long bass wires | Pin mobility up to 38% lower and 26% less loss of the upper partials. The bass sustains longer |
| Knock of the action | Up to 2 times stronger in the case and the soundboard for the treble keys |

The mean error in twelve frequency bands decreased from 5.5 dB to approximately 4.4 dB at medium velocity. From C3 to C7, most of the first six partials are within 6 dB of the recordings. Two old test limits asked for a treble sustain that no recorded note had. They now follow the recordings.

Measurements in this document from version 0.8.0 and earlier do not include these changes.

### Four pianos

[make.rs](../src/make.rs) describes each piano. The CFX is the reference. The other pianos have ratios to it for the length, core and tension of the strings, the hammers, the strike line, the losses, the unisons, the grip of the bridge, the soundboard and the voicing.

| Piano | Source of the ratios |
|---|---|
| Steinway D-274 | Differences between recorded single notes of a D-274 and a Yamaha concert grand, smoothed |
| Yamaha CFX | The model in the rest of this document |
| Fazioli F278 | Recorded single notes of a nine-foot Fazioli, in the same way |
| Bösendorfer 290 Imperial | Published dimensions and stringing, and the usual description of its tone. No free recording was available |

The Imperial has nine more keys, from C0 to G♯0. The pianos do not copy one particular instrument, and no manufacturer took part. openPS contains no recordings.

### Transverse vibration

Each mode stores velocity and displacement multiplied by angular frequency. Each time step rotates this pair of values and applies the loss. A struck wire has up to 192 transverse modes below 15 kHz.

Up to eight modes below 9.5 kHz also move in a second plane. The decay rate in that plane is 62% to 90% of the vertical rate. The effective length between supports changes the fundamental in each plane. Bending adds up to 0.4% to the frequency difference at higher orders.

Wire position can change the effective bending stiffness by up to 1.2% within a unison. The supports use the same projection for motion and return force. Three resonances represent motion in the plane of the bridge. See [Weinreich on the decay of a note](https://www.speech.kth.se/music/5_lectures/weinreic/motion.html).

### Longitudinal vibration

The uniform axial force equals `EA/4` times the sum of the squared transverse slope amplitudes. Here, `A` is the core area. The model uses up to 32 partials. Products of slopes drive up to four longitudinal modes with fundamental frequency `√(EA/μ)/(2L)`.

For axial order `k`, the two transverse orders must have a sum or difference of `k`. Inputs stop below 11 kHz to limit aliasing. The axial receiver response decreases from 8 to 11 kHz. The signs follow the strain at the bridge.

### Internal resonance

One-way excitation can produce excessive vibration near a longitudinal resonance. See section 3 of [Bank and Sujbert](https://home.mit.bme.hu/~bank/publist/dafx04.pdf).

At initialization, the solver finds transverse orders that differ by `k`. Their frequency sum must be within `min(f/2, 45 Hz)` of the axial resonance. The solver removes the selected pair from the one-way calculation.

The two-way calculation multiplies strain by longitudinal wave speed. The gradient of the slope product gives the exchange coefficients. An implicit midpoint step preserves the sum of the three squared values before damping. Other combinations and motion in the second plane do not use this exchange.

### Wire losses and pitch change

For plain wires, the bending energy fraction is `r(n) = Bn²/(1 + Bn²)`. The damping rate includes `π fₙ η [r(n) − r(1)]` per second. The estimated loss factor `η` is 0.0016. Subtraction of `r(1)` preserves the fundamental. Other losses depend on frequency and mode order. Wound wires also lose energy through friction in the winding.

See the [relation between stiffness and damping](https://euphonics.org/7-2-choosing-strings/) and the [decay of individual partials](https://webspace.eecs.qmul.ac.uk/s.e.dixon/pub/2015/ChengDixonMauch-ICASSP2015-Decay.pdf).

Every 16 frames, the solver estimates the increase in wire length from the [vibration energy](https://pubmed.ncbi.nlm.nih.gov/22280712/). For each mode, it adds the squares of velocity and scaled displacement. The weight of this sum is `1/(1 + Bn²)`.

The total multiplied by `EA/(16Tc²)` gives the approximate fractional frequency change at low orders. Here, `c` is the wave speed of a flexible string. The support correction is `L/(1.65L + 0.19 m)`. The solver limits the corrected value `x` with `x/√(1 + (x/0.006)²)`.

Each mode also has a sensitivity of `1/(1 + Bn²)`. As the wire loses energy, its frequency approaches the initial value. The model omits changes within a single vibration cycle.

### Sympathetic vibration and duplex segments

An open wire without a strike uses up to 12 primary modes. Motion of the supports can excite these modes. From F6 (MIDI 89) through C8, the 20 highest notes have no dampers.

Neighbouring keys pull on the same wooden bridge cap. Part of the local yielding of a bearing (`SHARED_BEARING`) thus reaches the wires of all other keys, in addition to the path through the soundboard. The same factor applies to the force and to the motion that returns, so the coupling cannot add energy. An open string answers a struck note at their common partials. The [resonance program](../examples/resonance.rs) measures the level, and a test requires that a fifth and an octave answer on all four pianos.

From D4 up, each wire has a short segment beyond each support. These duplex segments can vibrate with the damper down. Each has up to four modes through 15 kHz. The front and rear losses differ. Each segment applies force to its support and receives the same support velocity as the speaking length.

A spring and a damper in parallel represent the local support. At a wire length of 405 mm, the central compliance is approximately 30 nm/N. The relaxation frequency is 5.5 kHz. Compliance changes with wire length and decreases to zero at MIDI 40 and 91. Dissipative mobility decreases by up to 18% in this region.

A separate signal from the duplex segments contributes to frame radiation. See [Weinreich on mistuned unisons](https://www.speech.kth.se/music/5_lectures/weinreic/mistuned.html) and [duplex measurements](https://pubmed.ncbi.nlm.nih.gov/22280708/).

### Pedals and release velocity

Each [pedal linkage](../src/pedals.rs) has inertia, a spring, and damping. The rods and stops excite the case. The MIDI switch transition controls sostenuto capture and the soft pedal shift.

For Note Off velocity `v`, the estimated key return speed is `0.09 + 0.14(v/64)²` m/s. A neutral release uses `v = 64`.

### Damper contact

The higher of the key tail and the sustain tray supports the [damper head](../src/strings/damper.rs). Gravity lowers the head. Each wire pushes against the felt independently. Contact can stop and start again during [partial pedal travel](https://research.spa.aalto.fi/publications/papers/jasael-part-pedaling/).

Each half of a pad senses wire motion before the solver applies either reaction. This prevents opposite displacements from canceling each other. The solver subtracts an estimate of static sag. It uses up to 12 vertical modes below 6.5 kHz for a struck wire and four for sympathetic motion.

The compressed area determines the loss for each wire. The sideways force decreases faster than the normal force as the head lifts. The bass pads have more sideways grip than the treble pads. Lift-off gives the first four modes a small impulse. The estimated compression at rest is 0.38 mm.

### Repeated pedal operation

For a struck group, the solver adds the contact time across pedal changes. A new strike resets the total. Time counts only when each wire has at least 97% contact and the support is clear of the head.

The group must also have continuous contact for at least 150 ms after the last lift before calculation can stop. This interval prevents early removal of sympathetic vibration. It does not set the audible release time. A group without a strike uses only the current continuous contact interval.

### Short releases

The head reaction and the distributed felt loss remove energy simultaneously. The nominal mass is 8 to 16 g. The table gives the fraction of this mass that participates in the two contacts.

| Note | G3 | E4 | B♭5 | E6 |
|---|---:|---:|---:|---:|
| Fraction | 1 | 0.19 | 0.122 | 0.06 |

Spring stiffness and viscous drag change with effective mass. This keeps the static compression and free motion of the head approximately constant. Distributed loss decreases to 57% of its previous value from G3 to E4. It decreases again across the last five dampers to approximately 44% at E6.

To check a release, run `cargo run --offline --release --example diagnose -- --releases`. The check uses **Player**, an open lid, the hardest felt, 76% volume, no room, and no pedal. Each note starts from rest at velocity 79. The release occurs after 100 ms at velocity 64.

The reference is the stereo root mean square (RMS) level during the last 40 ms before release. The table gives the median change for the 28 notes from C♯4 to E6.

| Time after release | Before adjustment | After adjustment |
|---|---:|---:|
| 100–140 ms | −16.1 dB | −7.3 dB |
| 450–490 ms | −54.3 dB | −37.6 dB |

### Soundboard and bridges

The slope at the end of each wire determines the transverse force. Each key applies force at two adjacent points on one bridge. The bass bridge has two points. The long bridge has six. The same interpolation returns velocity to the wire and preserves work at the connection.

The soundboard has 268 bending modes through 4.55 kHz. The model includes stiffness along and across the grain, twist, crown, and rim support. Each of eight spaces between ribs has ten standing waves. The cutoff frequency varies inversely with the square of the rib spacing.

Each local mode receives force and returns velocity at the same point. Two wider frequency bands per space represent leakage and other modes. Both the complete board and the local modes change wire motion. The radiation calculation uses a spatial average to limit cancellation at individual points.

The geometry and losses are estimates. See [Ege and Boutillon’s study of an upright soundboard](https://arxiv.org/abs/1212.3068), the [reduced plate model](https://arxiv.org/abs/1305.3057), and [the CFX design changes](https://sg.yamaha.com/en/news/2022/20220302-cfx-yamaha-concert-grand-piano.html).

### Bridge, frame, and case

Mobility is the ratio of velocity to applied force. Each group of wires and its duplex segments share the local pin mobility. The [bass calculation](#balance-at-the-wound-bass-break) changes this mobility for wound wires. The plain wire curve applies to the complete group.

Four damped mass and spring systems and one broad bridge resonance represent additional motion. Their velocities contribute to radiation and mechanical load. A residual conductance removes energy.

The front support uses the opposite sign for even modes relative to the bridge. Its force drives two frame resonances. The return velocity uses the same sign change. Axial force drives three bridge rocking resonances. These contribute to radiation only.

Key impacts and hammer reactions excite 32 case resonances at the key position. The model calculates this [short structural sound](https://euphonics.org/11-2-hitting-strings-the-piano-and-its-relatives/) separately from the sustained sound.

### Radiation from the complete board

For frequency `f` in Hz, the effective inverse mass is `0.018 / (1 + (f/850)^1.68)` per kg. The amplitude decay rate is `6.3 + 0.037f` per second. These are estimates at the bridge.

The [Rayleigh integral](https://pp.bme.hu/eecs/article/download/21181/9751/141691) uses a grid of 32 × 44 cells for modes below 1.28 kHz. Each cell contributes its signed displacement shape multiplied by area and divided by distance. The solver groups the travel times into 24 delays at intervals of eight frames.

Symmetric and antisymmetric shapes give two receiver positions. A time difference with limited bandwidth converts velocity to an estimate of pressure. The weight of this calculation decreases from full at 805 Hz to zero at 1.28 kHz. The local rib response then supplies the higher frequencies.

### Listening positions

The model uses a sound speed of 343 m/s. It continuously calculates all three stereo signals. A change of position mixes the old and new signals for approximately 0.14 s. The physical state stays continuous.

| Position | Receiver paths |
|---|---|
| **Player** | Approximately 0.7 m from the case and 1 m from the panel. The bridge path around the rim is 1.27 m. |
| **Strings** | Two receivers inside the lid. Both use 17 cm for the common plane wave. |
| **Hall** | A pair with smaller separation approximately 4.2 m away. Room reflections have a larger effect here. |
| **Free** | Two ears, 18 cm apart and 1.27 m above the floor, at a place that you choose. |

For **Free**, [acoustics.rs](../src/acoustics.rs) calculates the paths from both halves of the soundboard and of the action to each ear. The level decreases with the distance to the power of 0.7. The head shades the ear on the far side. At the bench and in the hall, the ratio between the ears agrees with the fixed pairs. The raised lid screens the bass side: the model keeps the long wavelengths there and decreases the rest. Close to the strings, the sound changes to the pair of **Strings**. The six first reflections of the room use the new place too. While you move the head, two fixed places crossfade in 25 ms. This prevents a change of pitch. The exponent, the shading, and the screen are estimates.

Each close receiver uses an area average and eight local paths. Each path includes distance loss, angular loss, one lid reflection, and an edge contribution of opposite polarity. The model mixes fixed reflections for three lid positions to prevent pitch changes. The exposed treble end has more weight than the covered bass end.

Eight additional paths of 1.39 to 3.32 m represent returns from the rim, braces, and lid. Each receives a high-pass signal from one bridge region. A low-pass reflection precedes a Householder scattering junction. As the lid opens, the reflection amplitude decreases from 0.81 to 0.58. These paths remain active with **Room** at zero.

See [DPA’s microphone placement measurements](https://www.dpamicrophones.com/mic-university/background-knowledge/piano-sound-fields-and-miking-implications/) for the effect of receiver position. The path lengths and gains in openPS are estimates. See the [player guide](playing.md#listening-position) for application settings and the [developer guide](development.md#offline-scores) for offline settings. The library starts in **Player** with balanced felt.

### Radiation from the action

Two sources represent the case, keys, and keybed. Each source is 32 cm from the center line, 54 cm toward the front, and 79 cm above the floor. Distance sets the travel time and inverse distance gain. The shorter path is 0.57 m for **Strings**, 0.65 m for **Player**, and 3.66 m for **Hall**.

The front of the case reduces the rail sound at the bench. A filter with one pole and a coefficient of 0.06 at 48 kHz tracks the low frequencies. The direct and room paths subtract 77% of this component. A smaller signal also goes to the ribs. These radiation factors do not change hammer contact or bridge feedback.

See [Askenfelt and Jansson](https://www.speech.kth.se/music/5_lectures/askenflt/keybott.html) for the timing of the key stop and hammer contact.

### Panel and rib paths

High frequencies travel faster along the panel. The close paths have relative lengths of 0.57 and 0.58. The distant paths use 1.32 and 1.30. A filter on the distant paths has a half-power frequency near 4 kHz at 48 kHz. The previous value of 1.9 kHz reduced the difference between soft and hard treble strikes.

Eight paths carry reflections from the ribs and rim. Each receives local bridge motion, case vibration, and the common panel wave. The polarity of the case and panel signals alternates across ribs. Transit times range from 1.9 to 8.7 ms before dispersion.

First-order all-pass filters give the frequency-dependent delay. An orthogonal junction distributes the waves between paths. The loss filter has a nominal pole at 4.45 kHz for a 5 ms path. Longer paths have more loss. These paths change radiation only. See [Bank’s treatment of soundboard synthesis](https://home.mit.bme.hu/~bank/thesis/pianomod.pdf).

### Air pressure and lid

Eight standing waves with leakage represent the air above the board. The solver uses the estimated mean height at three lid positions. Leakage increases as the lid opens.

Board velocity produces air flow through an effective area of 0.065 m² per region. The pressure applies an opposite force through the same areas and mode shapes. The receivers get the pressure signal after a delay. See the [model of coupled air and body motion](https://www.numdam.org/item/M2AN_2014__48_5_1241_0/).

Closing the lid decreases the transmission of high frequencies to the outside. It also decreases the length of the internal reflection path. The model does not calculate the complete exterior pressure field or all diffraction paths.

### Room and output

Two panel sources each have one reflection from each of six room surfaces. The distance to the image source sets the delay and spreading loss. A [feedback delay network](https://researchportal.tuni.fi/files/22054898/2020_ICASSP_FDFDN.pdf) with 16 paths calculates the later reflections.

The design times for a 60 dB decrease are 1.33 s at zero frequency and 0.64 s at 6 kHz. At **Room** 0%, the external reflections fade. The engine then clears the delay history and stops the room calculation. The body and lid remain active.

The output limiter gradually reduces gain above 0.70 of full scale.

## How to read the measurements

Each comparison identifies the versions or adjustments under test. The results describe changes in the simulation. They do not set performance limits for an acoustic piano.

Some sections include measurements from reference recordings for comparison. Neither openPS nor the diagnostic program loads these recordings.

## Action balance at the player

The [diagnostic program](../examples/diagnose.rs) uses ten strikes on C5, E5, G5, C6, and E6. The velocities range from 56 to 66. The felt is balanced and **Room** is 38%. Each fundamental exceeds 500 Hz. This permits a separate measurement of the impact near 275 Hz.

1. Apply a Hann window to the first 39 ms of each strike.
2. Add zeros to a total of 8,192 frames.
3. Add the squared spectral magnitudes of the two channels.
4. Divide the power from 65 to 400 Hz by the total power.
5. Calculate the median of the ratios in dB.
6. For the body of the note, measure stereo RMS from 48 to 120 ms.

| Player, closed lid | Median low band | Body RMS |
|---|---:|---:|
| Previous model, isolated strikes | −4.1 dB | −43.9 dBFS |
| Revised model, isolated strikes | −18.2 dB | −42.2 dBFS |
| Previous live take | −4.2 dB | −43.8 dBFS |
| Revised live capture, reconstructed notes | −18.4 dB | −42.1 dBFS |

A simultaneous digital piano recording gave approximately −17.4 dB. The file started approximately 5.4 s earlier. A change of ±3 ms in alignment gave values from −17.9 to −16.8 dB. The recording paths and encoding differed. Compare results for the same receiver between builds.

## Balance at the wound bass break

At MIDI 34, the number of wound wires increases from two to three. A third wire shares the contact area of the first two. For `N` wound wires, the effective number of contact regions is `A = min(N, 2)`.

The solver divides pin mobility by `A`. It multiplies the bridge lever by `√(A/N)` for outgoing force and return velocity. Each wire keeps its own motion and contact. The area limit is an estimate.

The isolated note check uses **Player**, open lid, hardest felt, 38% room, and velocity 77. The reference is the mean of the median levels for MIDI 29–33 and 41–45 in dB. The table gives the excess of the median for MIDI 34–40 above this reference.

| Interval | `a6cb7a3` | After adjustment |
|---|---:|---:|
| 5–63 ms | 1.80 dB | 0.03 dB |
| 110–242 ms | 4.11 dB | 2.38 dB |

The [regression test](../tests/piano.rs) also uses velocities 45 and 110. The [diagnostic](../examples/diagnose.rs) plays chords from rest without pedal at velocity 77. The root moves from MIDI 22 to 48. Each value below is the difference in dB between the loudest and quietest chord.

| Intervals in semitones | 6–75 ms before | 6–75 ms after | 106–246 ms before | 106–246 ms after |
|---|---:|---:|---:|---:|
| 0, 4, 7 | 3.35 | 2.15 | 6.77 | 5.44 |
| 0, 3, 7 | 3.68 | 2.51 | 6.35 | 5.05 |
| 0, 7, 12 | 6.20 | 5.47 | 7.10 | 6.35 |

### Short treble strings

The distance from the front support to the strike point is 10.6% of the speaking length at F♯6. It decreases to 8.1% at C7 and 4.9% at C8. A small position change can have a large effect on the second partial. See [Conklin’s discussion of strike position](https://www.speech.kth.se/music/5_lectures/conklin/whereshould.html).

Additional support mobility reaches 0.165 mm/s per newton at F♯6. It decreases by half every 3.8 semitones above F♯6. Additional compliance reaches twice the central estimate for the wire length. This permits rapid initial energy loss when the three wires move together.

Near the rim, axial tension has less effect on bridge rocking. It still changes pitch. Fast, hard strikes transfer more shank motion to the frame. The key return path stays the same.

The dry check uses individual notes from MIDI 89 to 100 at velocity 102. The reference is stereo RMS from 10 to 70 ms. The table gives the median change for two revisions of the support.

| Interval | Before | After |
|---|---:|---:|
| 365–425 ms | −5.9 dB | −12.3 dB |
| 900–960 ms | −14.6 dB | −26.3 dB |

The [Iowa isolated piano notes](https://theremin.music.uiowa.edu/MISpiano.html) give a separate listening reference. The instrument, microphones, room, and touch differ. [Wogram’s measurements](https://www.speech.kth.se/music/5_lectures/wogram/decay.html) describe early decay. [Weinreich’s account of aftersound](https://www.speech.kth.se/music/5_lectures/weinreic/motion.html) explains how coupling changes the subsequent sound.

The earlier strike position study preceded the support change. It used velocity 72 with each key down.

1. Measure stereo energy in 40 ms windows at 10 ms intervals.
2. Use the highest energy in the first 15 windows as the reference.
3. Find six consecutive windows at least 20 dB below the reference.
4. Measure the time from the strike to the start of the first such group.

The note can remain audible after this interval.

| Key | Before | After |
|---|---:|---:|
| C6 | 1.49 s | 1.49 s |
| C7 | 1.22 s | 1.23 s |
| C8 | 0.76 s | 0.76 s |

### Touch across the keyboard

The model uses the normalized input `u` and the [reference speed](#key-velocity-and-hammer-speed) `v`. Before the mass correction, the speed in m/s is

```text
v + (v − 0.24) × ((1 − u⁴) × (0.10 M − 0.40 H) − u⁴ × 0.07 H)
```

| Factor | Increase from 0 to 1 | Constant at 1 | Decrease to 0 |
|---|---|---|---|
| `M` | E3 to C4 | C4 through A4 | A4 to F5 |
| `H` | F5 to A6 | A6 through C8 | None |

Both factors start at zero and change linearly between the specified notes. The minimum speed stays constant. At A6 and above, the maximum speed before the soft pedal correction is approximately 6.32 m/s. The calculation does not change the saved MIDI curve or output gain.

From E6 to G7, the additional width factor increases from zero to 0.65. The same progression increases the shank reaction at the rail. The key stop transfer stays constant.

Above C7, additional pin mobility increases to 0.035 mm/s per newton at F7. It stays constant through A7 and decreases to 0.014 at C8. The front duplex uses a separate offset for each wire. See the [measured response and spontaneous ring at E7](research.md#what-changed).

## Single notes at the bench

Use the [single note score](development.md#offline-scores) to compare eight notes at equal velocity. Keep the playback level constant. Listen to the initial sound and the subsequent change in tone. Then compare A4 and E5 at three velocities.

The [University of Iowa Steinway B recordings](https://theremin.music.uiowa.edu/MISpiano.html) and a separate digital piano take helped identify differences in the initial sound. Neither source gives a measured CFX response. Three changes affected the sound at the bench.

### Hammer response

The correction increases linearly from zero at C4 to full strength at G4. It stays constant through E5 and decreases to zero at C6. At full strength, the mass ratio increases from 0.81 to 0.925. The main compression multiplier is 0.38 and the rapid fiber stiffness multiplier is 0.47. See [Russell and Rossing](https://www.acs.psu.edu/drussell/Publications/pianohammer.pdf) for the effect of hammer properties on the force spectrum.

### Bridge response

The two central regions of the long bridge have more mobility in the 286 and 655 Hz bands. The projection between the two planes of vibration changes gradually along the keyboard. Both directions of coupling use the same projection. See [Weinreich](https://www.speech.kth.se/music/5_lectures/weinreic/motion.html) for the effect on decay.

### Sound pressure

Path differences along the ribs decrease the pressure of short waves. For each mode, the area factor is `0.24 + 1.26 exp(−(2π f σ / 343)² / 2)`. The estimate for `σ` is 38% of the local rib spacing. This factor changes radiation only. See [Ege and Boutillon](https://arxiv.org/abs/1210.5109) for the transition from complete board motion to local motion.

### Attack level

The diagnostic uses **Player**, the hardest felt, and no room. Each note starts from rest.

1. Apply a 36 ms Hann window that starts 5 ms after Note On.
2. Add the spectral power of both channels from 3 to 7 kHz.
3. Divide this sum by the stereo power within 125 Hz of the nominal fundamental.
4. Calculate the median ratio in dB for the 17 keys from E4 to G♯5.

| Lid | Velocity | `affb142` | `a6e0b4e` |
|---|---:|---:|---:|
| Open | 48 | −31.0 dB | −45.0 dB |
| Open | 74 | −26.0 dB | −37.6 dB |
| Open | 114 | −20.8 dB | −28.7 dB |
| Closed | 48 | −35.0 dB | −46.3 dB |
| Closed | 74 | −30.0 dB | −40.3 dB |
| Closed | 114 | −25.3 dB | −32.9 dB |

The next check used held notes from C4 to C6 at velocity 74 with the lid open. The reference interval was 5 to 65 ms.

| Interval | Previous median change | Revised median change |
|---|---:|---:|
| 365–425 ms | −3.5 dB | −4.7 dB |
| 965–1025 ms | −11.6 dB | −14.7 dB |

Some upper notes lost energy more slowly than the acoustic examples. Beats between the wires can still change the level after the first second.

### Adjacent keys

The check used MIDI 56–88 at velocities 20, 32, 48, 60, 74, 88, 100, 114, and 127. Stereo level from 10 to 110 ms increased at each velocity step. The table gives the largest difference between adjacent keys with the room off.

| Position | Felt | Lid | Before | After |
|---|---|---|---:|---:|
| Player | Hardest | Open | 4.35 dB | 3.69 dB |
| Player | Hardest | Closed | 5.00 dB | 3.74 dB |
| Strings | Balanced | Open | 3.94 dB | 4.12 dB |
| Hall | Hardest | Open | 5.14 dB | 5.98 dB |

The largest difference in **Hall** occurred between G♯4 and A4 at velocity 48.

## Pressure across the ribs and the first 32 ms

Each strip between adjacent ribs has a bending profile that follows half a cosine wave. The pressure calculation adds the near and far contributions at their respective arrival times. Long waves add in phase. Short waves can partially cancel, particularly near the middle of the keyboard.

Part of the pressure comes from the narrow area below the bridge. The rest of the panel uses a time reference eight frames after the start of the strip response. The velocity that returns to the wires has no additional delay. The strip widths and gains are estimates. See [Ege and Boutillon](https://arxiv.org/abs/1305.3057).

The attack check uses 31 notes from C3 to F♯5 in **Strings** with open lid, balanced felt, and no room. Each attack column gives the median energy from 3.5 to 8 kHz relative to total energy in dB. The Hann window covers the first 32 ms. Each body column gives the unweighted stereo RMS level from 80 to 180 ms.

| Velocity | Attack at `1f4a03e` | Revised attack | Body at `1f4a03e` | Revised body |
|---:|---:|---:|---:|---:|
| 46 | −30.0 dB | −40.1 dB | −36.9 dBFS | −37.6 dBFS |
| 82 | −29.2 dB | −36.9 dB | −28.1 dBFS | −28.5 dBFS |
| 112 | −27.1 dB | −31.3 dB | −21.3 dBFS | −21.9 dBFS |

The change in the attack was larger than the change in the body. The two builds differ in felt, action, and board response. This comparison cannot isolate the effect of one change.

## Touch and sustain in Strings

Run the [full diagnostic program](development.md#diagnostics) for the current results. This check uses **Strings**, an open lid, balanced felt, and no room. All velocities refer to the input after the MIDI curve.

The first two rows give the mean increase in dB across each octave during the first 125 ms. The other rows compare 100 ms intervals that start at Note On and one second later. The key stays down at velocity 85 with the pedals up.

| Measurement | v0.6 | v0.7 | v0.8 |
|---|---:|---:|---:|
| C4–B4, velocity 95 to 127 | +4.9 dB | +7.4 dB | +7.6 dB |
| C5–B5, velocity 95 to 127 | +5.0 dB | +7.5 dB | +7.6 dB |
| A4 at one second | −25.5 dB | −12.3 dB | −9.7 dB |
| G5 at one second | −38.9 dB | −11.8 dB | −10.5 dB |
| C6 at one second | −35.3 dB | −14.2 dB | −11.1 dB |

A second check holds each note from C4 to C7 for five seconds at velocity 120 with the pedals up. From 0.5 s, the check compares each 100 ms stereo RMS level with the lowest previous level.

| Recovery after a decrease in level | v0.7 | v0.8 |
|---|---:|---:|
| Median of the maximum recovery for each note | 5.1 dB | 0.3 dB |
| Notes with a recovery of 6 dB or more | 14 of 37 | 4 of 37 |

Beats can move a low level to a different time. A smaller recovery does not establish a longer total decay. Compare several intervals.

Tracks 5, 14, and 17 of [Bavouzet’s Haydn sonatas, volume 9](https://www.chandos.net/products/catalogue/CHAN%2020131) contain exposed notes on a CFX. In the opening chord of track 14, the upper partials continued longer than in the dry simulation. The room, microphone positions, and velocities differed.

## Bass and room checks

The reference is the [recorded CFX bass scale](https://assets-eu.researchsquare.com/files/rs-9307819/v1/10fbed9d91e7f1e13d0a0fd5.wav) from [Tominaga and Sato](https://doi.org/10.21203/rs.3.rs-9307819/v1). The recording has a sample rate of 44.1 kHz. The simulation uses 48 kHz. The recording includes room reflections and some overlap between notes.

The simulation plays MIDI 21–46 at intervals of 0.5 s. Versions before 0.6 used velocity 125. Versions 0.6 and 0.7 used 116. Both settings gave approximately 5 m/s with the applicable velocity curve.

1. Apply a 440 ms Hann window from the start of each note.
2. Add the squared Fourier magnitudes of both channels in each band.
3. Divide each sum by the total spectral energy for that note.
4. Calculate the mean of the ratios in dB for the 26 notes.

| Band in Hz | Recorded CFX | v0.4 dry | v0.5 dry | v0.6 dry | v0.8 dry |
|---|---:|---:|---:|---:| ---: |
| 60–120 | −5.8 | −5.6 | −4.9 | −6.2 | −6.0 |
| 120–240 | −5.8 | −6.0 | −6.9 | −5.7 | −6.3 |
| 240–480 | −9.3 | −9.5 | −9.3 | −9.5 | −10.4 |
| 480–960 | −8.9 | −8.7 | −8.9 | −9.2 | −8.5 |
| 960–1920 | −10.0 | −9.5 | −12.3 | −10.8 | −10.9 |
| 1920–3840 | −18.1 | −16.8 | −20.2 | −17.5 | −18.9 |
| 3840–7680 | −33.3 | −33.5 | −36.9 | −32.3 | −32.4 |

All simulation columns use **Player**, an open lid, and no room. The separate original report for version 0.4 used 46% room. The levels have no absolute sound pressure calibration.

| Measurement | v0.4 | v0.5 | v0.6 |
|---|---:|---:|---:|
| Bass scale, velocity 125, first 45 ms | −20.7 dBFS | −20.7 dBFS | — |
| MIDI 21–47, velocity 80, first 30 ms | −27.8 dBFS | −29.4 dBFS | −27.5 dBFS |

At velocity 80, the mean from 200 to 300 ms changed by less than 0.1 dB between versions 0.4 and 0.5. In a separate dry check, A1 at velocity 126 increased from −20.3 to −17.3 dBFS in the first 100 ms. This result includes a 1 dB decrease in master gain.

## Repeated notes and touch

The references are the previews of [Jean-Efflam Bavouzet’s Haydn sonatas, volume 9](https://www.chandos.net/products/catalogue/CHAN%2020131) at Potton Hall. Track 2 contains repeated notes near 57.23 s. Track 10 contains them near 10.63 and 25.48 s. Times start at the beginning of each preview. The velocities and pedal positions are unknown.

The diagnostic plays each note seven times at intervals of 175 ms. Each release occurs after 116.7 ms. The velocities are 40, 40, 75, 75, 114, 114, and 114. Wire motion continues between strikes.

The measurement uses both channels and a Hann window for the first 80 ms. For partial `k` and nominal equal temperament frequency `f`, the band is `kf ± (24 + 0.004k²f)` Hz. The table gives the mean level relative to the fundamental for two soft strikes or three accents.

| Passage | Third partial in recording | v0.5 dry | v0.6 dry | v0.8 dry |
|---|---:|---:|---:| ---: |
| F5, quiet | −35 dB | −33 dB | −25 dB | −32 dB |
| G5, accented | −19 dB | −31 dB | −15 dB | −19 dB |
| C6, accented | −21 dB | −42 dB | −26 dB | −24 dB |

The three G5 accents differed. In version 0.6, the third partial increased from approximately −31 to −15 dB as velocity increased. In version 0.5, it decreased from −27 to −31 dB. The fourth partial of quiet F5 changed from −30 to −39 dB. The recorded value was −42 dB.

The recordings helped set the model parameters. They cannot provide an independent check of these adjustments.

## Treble checks

The first four previews of [Jean-Efflam Bavouzet’s Haydn sonatas, volume 7](https://www.chandos.net/products/catalogue/CHAN%2010998) give a second CFX reference at Potton Hall. Track 4 starts with B5 and a quieter lower note. The table gives approximate levels relative to the fundamental early in the note. The simulations used velocity 70 without room reflections.

| Source | Second partial | Third partial | Fourth partial |
|---|---:|---:|---:|
| Recording | −21 dB | −31 dB | −45 dB |
| v0.4 | −22 dB | −20 dB | −22 dB |
| v0.5 | −21 dB | −30 dB | −34 dB |

The diagnostic uses a Hann window from 10 to 100 ms. The two measurements use different groups of keys.

- **Mean upper energy** uses MIDI 69–93. It gives the mean fraction of total energy above 2.6 times the nominal frequency in dB.
- **Strongest overtone ratio** uses MIDI 84–108. It compares energy above 1.7 times the nominal frequency with energy within 6% of that frequency. The table gives the largest ratio.

| Metric | MIDI velocity | v0.4 dry | v0.5 dry | v0.6 dry | v0.8 dry |
|---|---:|---:|---:|---:| ---: |
| Mean upper energy | 40 | −15.7 dB | −28.3 dB | −30.5 dB | −28.3 dB |
| Mean upper energy | 70 | −15.7 dB | −27.7 dB | −29.7 dB | −26.4 dB |
| Strongest overtone ratio | 40 | +5.1 dB | −20.3 dB | −20.1 dB | −15.7 dB |
| Strongest overtone ratio | 70 | −0.2 dB | −23.0 dB | −17.5 dB | −12.4 dB |

At velocity 70, the maximum ratio increased in version 0.8. Strike position, felt contact, and stereo cancellation have a large effect on the highest octave.

A separate room check compares 0% and 46% room on all 88 keys at velocity 80. It measures the level change in the first third of a second.

## Capturing the live signal

The [recorder](../src/host/recording.rs) receives stereo frames after volume control and peak limitation, before device conversion. It uses a circular buffer of 262,144 frames. See [Apple’s guidance on render callbacks](https://developer.apple.com/library/archive/qa/qa1715/_index.html).

The audio callback stores two floating-point bit patterns per frame. One release operation publishes the frame count for the complete block. The writer uses an acquire operation before it reads the frames. After the write, it publishes the read position.

A stop request clears the active bit in the word that contains the frame count. A separate identifier for each take prevents a late block from entering the next take.

Only the writer creates files, converts samples to 24-bit PCM, and updates the [WAV header](https://learn.microsoft.com/en-us/windows/win32/api/mmreg/ns-mmreg-waveformatextensible). It updates the length approximately once per second. At stop, it completes all published frames. The writer does not normalize the recording. Offline scores use 16-bit PCM.

## Real-time checks

A historical version 0.8 check used an Apple silicon Mac and a release build. The check used **Strings**, full sustain, velocity 90, no room, and blocks of 128 frames. The first note was MIDI 60. Each subsequent note advanced 17 keys with wraparound.

One second of audio took approximately 0.29 s for eight notes and 0.38 s for 20 notes. With 88 simultaneous strikes, some blocks took approximately 3.4 ms. The available time was 2.67 ms per block. The [current timing program](development.md#processing-time) distributes notes evenly across the keyboard.

The macOS host uses [CoreMIDI timestamps](https://developer.apple.com/documentation/coremidi/miditimestamp) and two Core Audio clock queries. Native code reads the unaligned 64-bit timestamp from the system packet. Safe Rust handles the queue, event timing, and sound calculation. See [architecture and safety](development.md#architecture-and-safety).

## How to judge progress

Automated tests check energy, tuning, audible output on all keys, and the response to velocity. They also check the pedals, bridge transfer, longitudinal vibration, duplex segments, and repeated strikes. Other tests cover receiver delays, position changes, lid response, room decay, block boundaries, and reset.

The largest uncertainties are the CFX string dimensions, hammer force curves, bridge mobility, and directional radiation. Soft strikes in the highest octave are particularly sensitive to the felt parameters.

For an independent comparison, use this procedure.

1. Record one instrument at known velocities and microphone positions.
2. Include releases, repeated notes, and intervals that cause sympathetic vibration.
3. Compare the initial spectra, partial frequencies, beat rates, decay rates, and stereo coherence.
4. Keep separate passages for the final comparison.
5. Match the playback levels.
6. Do a blind listening test with the separate passages.

Numerical tests alone cannot show that a listener hears the same sound from both instruments.
