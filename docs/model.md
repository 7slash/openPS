# Concert grand model

The reference instrument is the 2022 Yamaha CFX, an 88-key, 2.75 m by 1.60 m concert grand with a European spruce board, maple bridge, walnut and felt hammers, and three pedals. Yamaha's [construction overview](https://usa.yamaha.com/musical-instruments/pianos/products/grand-pianos/cfx-02/index.html) and [launch specifications](https://www.yamaha.com/ja/news_release/2022/22030201/) inform that choice. No recording, impulse response, vendor software, vendor logo or measured CFX scale is included. Assume an individual instrument would need to be measured and voiced before claiming a match.

## Simulation plan

| Subsystem | Real-time representation for v0.1 | Higher fidelity target |
|---|---|---|
| Finger, key and action | Strike velocity, travel through let-off, ballistic hammer, key bed and return impacts | Key inertia about balance pin, jack, roller, shank flex, repetition spring, backcheck, friction and regulation |
| Felt and hammer head | Nonlinear compression at the moving wire contact, loss on unloading, finite contact patch, shifted action | Measured per-hammer hysteresis and grooves |
| String scale | Wound bass, steel treble, 1 to 3 independent wires, stretched tuning, stiff transverse modes with individual losses | Actual bearing lengths, gauges, wrap, tensions, partial decays, longitudinal waves, both polarizations throughout the spectrum, duplex terminations and nonlinear tension |
| Dampers and pedals | Damper settling and lift, undamped treble, partial sustain, sostenuto capture and soft shift | Distributed damper felt contacts, trapwork and pedal noise |
| Bridges and case | Shared mechanical mobility, return to other strings, lossy soundboard modes and key impacts | Measured bridge mobility at each string, ribbed orthotropic plate with crown, rim, frame, posts, floor coupling |
| Air, lid and room | Stereo radiation, air paths, lid shading and reflection, room reflections with frequency-dependent losses | Measured directivity, diffraction, transmission through panels, 3D wave field, listener and microphone response |

This separates the computationally small vibrating subsystems from the desktop host. The rate is 48 kHz. An offline render and live playback must exercise the same sample generator. The practical criterion for each approximation is what it changes in a recording, including attacks, tuning across the compass, partial decay and how notes interact under the pedals.

## Physical references

- [Chaigne & Askenfelt, numerical model of a struck piano string](https://doi.org/10.1121/1.408459) for the variables involved in hammer contact and force at the bridge.
- [Chabassier, Chaigne & Joly, modeling and simulation of a grand piano](https://pubmed.ncbi.nlm.nih.gov/23862839/) for the coupling between physical subsystems.
- [Ege & Boutillon, reduced soundboard models](https://arxiv.org/abs/1305.3057) for the importance of mobility and radiation.
- [Weinreich, coupled motion of piano strings](https://www.speech.kth.se/music/5_lectures/weinreic/motion.html) for unisons, polarization and aftersound.
- [Bank & Sujbert, longitudinal string vibrations](https://doi.org/10.1121/1.1868212) for the relationship between transverse motion and extra partials.

## What the solver computes

**Action.** The MIDI or computer-key velocity sets the speed near escapement. The action model integrates the remaining key travel, bottoming and return. After let-off, a separate hammer mass flies under gravity and the sum of all contacting string forces. Repeated notes keep the wire motion. A restrike starts outside the nearest moving string so it cannot preload the felt artificially.

**Contact.** Each wire responds at a finite-width strike patch. The solver sums its modal displacements and velocities at the patch, then calculates positive compression between the hammer and the moving wire. Felt force varies cubically with compression and depends on relative speed for hysteresis. A short Newton solve incorporates mechanical compliance. An impulse work bound stops the felt returning more energy than it has absorbed. Una corda shifts the hammer away from one string on multi-wire keys and changes effective stiffness and speed.

**Strings.** The estimated scale uses 9 singles, 14 doubles and 65 triples, or 232 independently evolving wires. Tuning stretches from 17 cents flat at A0 through A4 at 440 Hz to 31 cents sharp at C8, with smaller offsets within each unison. For tension T, length L, Young's modulus E and second moment of area I, the stiffness factor is B = π²EI / (TL²). For fundamental f, mode n runs at n f √((1 + B n²) / (1 + B)). Wire mass per unit length follows from the desired fundamental and tension. Winding is represented by the effective mass and a separate core diameter.

Each modal state stores angular frequency times displacement and the instantaneous velocity. One time step rotates this pair and applies loss. The model keeps up to 96 transverse modes per struck wire below 15 kHz. Up to four low modes also have a second, weakly radiating polarization. A squared-slope term approximates the axial force of low modes. This omits propagating longitudinal waves and time-varying tuning from tension. Unstruck open wires track up to four primary modes for sympathetic resonance. Closed dampers eventually put the wire to sleep. MIDI notes 89 and above have no dampers in this estimate.

**Soundboard.** Modal end slopes produce transverse force at the bridge. Two spatial weightings distribute it over an anisotropic plate with estimated spans and damping. The resulting velocities feed back through those same weightings to all participating wires. This changes the rate of energy loss and excites other strings even when they have never been struck. Local mobility also represents unresolved plate modes. The air signal uses separate radiation weights and a band-limited approximation to acceleration.

**Acoustics.** The two listening positions receive direct, cross-body and lid-reflected paths at an assumed sound speed of 343 m/s. Lid opening changes frequency-dependent transmission and path lengths. Early room paths and an eight-path scattering network with lossy wall reflections approximate a room with a low-frequency decay time of about 1.55 seconds. A soft output limiter acts above 0.7 full scale. The air model has no spatial mesh, diffraction solver or acoustic feedback into the plate.

## How to judge progress

The automated checks cover 88-key audibility, pitch near A4, level response, pedal isolation and re-pedalling, bridge transfer, lid filtering, deterministic block splitting, extreme restrikes and reset. These tests establish behavior and numerical robustness. They cannot establish perceptual equivalence.

The largest unknowns are the actual CFX scale, hammer force curves by velocity, mobility through the bridges, and directional radiation with each lid position. The top octave at low velocity is especially sensitive to the felt estimates. A useful next calibration pass would measure a specific instrument across pitches and dynamics, including damper releases, sympathetically ringing intervals and repeated notes. Compare onset spectra, partial offsets, beating rates, decay slopes and stereo coherence. Validate on held-out passages with level-matched blind listening. Measurements could inform parameters while keeping playback entirely procedural.
