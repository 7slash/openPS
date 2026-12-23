# Piano research log

Use this log to connect a listening observation to its sources, baseline revision, experiment, decision and remaining uncertainty. Keep recordings outside the build. Evidence about the response of one piano does not establish a target level for another.

## 2026-12-23 · DAW readiness assessment

At `f9b3778` the Rust piano already accepts events between render calls. The model runs at 48 kHz. The standalone Mac host owns the output device and shares some controls and window state across the process. A plug-in needs independent instance state, timed events from the host, rate handling, parameter automation, session recall and offline bounce tests. The [existing timing measurements](model.md#real-time-checks) warrant testing dense attacks at small buffers.

For a Mac-first prototype, evaluate a stereo Audio Unit instrument inside the existing app. [Apple's extension documentation](https://developer.apple.com/documentation/avfaudio/creating-an-audio-unit-extension) describes the AUv3 target. [Apple lists compatible hosts](https://support.apple.com/en-us/102239) and [Ableton lists AUv3 support from Live 11.2 on Mac](https://help.ableton.com/hc/en-us/articles/5937501570460-Supported-Plug-in-Formats). For wider compatibility the [VST3 SDK license](https://github.com/steinbergmedia/vst3sdk/blob/master/LICENSE.txt) requires preserving its notices. No SDK or framework added and no DAW compatibility tested during this assessment.

## 2026-12-22 · SEVENSLASH fallboard and wire visibility

Starting from `956b850`, the player's close front photograph located the gold lettering over the reflected key tops. The [lettering](../art/cfx/lettering.py) uses original capital outlines and measured spacing on the front plane. The letter dimensions are estimates. The SolidCraft command reference for custom planes and extrusion profiles guided the ten raised brass solids, including the counter in the A. The two keybed thickness checks retained 914 closed bodies. No font file or photographic texture is used.

The first front lighting pass produced a broad gray reflection across the flat cheeks and apron. The player asked for the reflections to follow the edges. In the [front rig](../art/cfx/instrument.py) the low strip returns off the bevel and a higher, narrower light traces the rail. The case and key shaders are unchanged. On the test crops the median 8-bit luma in a patch on the right end block fell from about 51 to 1. The lower edge retained a bright line. This comparison describes the two renders, not a measurement of piano lacquer.

Compared a 256-sample raw crop to the same strings with up to 512 samples, high-quality guided denoising and a 1.16-pixel filter. The raw image showed grain in the wood between wires. The second pass preserved the three distinct paths and showed the soundboard grain cleanly. The [render settings](../art/cfx/README.md#application-portraits) use the Cycles sampling and denoising properties documented in the installed Blender 5.3.1 Python API and Cycles add-on.

The first single-line overlay could illuminate empty space between strings. [Projection](../art/cfx/views.py) now follows the geometry of all 243 wires. Blender's installed `Scene.ray_cast`, `Camera.view_frame` and `world_to_camera_view` references establish the evaluated world-space ray and the frame conventions. Reverse projection caught false breaks at the copper winding ends, and showed that the treble cheek covers part of the C8 key in Side. The windings now carry their own wire's identity. A sightline through the corner of the end block clips the key.

The Blender and Apple Model I/O round trips returned 548 meshes for the concert grand, 463 for the plate study with keys, and 17 in the bare casting. The original scene and both keyboard exports contained all ten brass letters in order. The isolated casting has no lettering.

The first 4160-pixel portrait showed a black sliver below a rolled port. A camera ray returned the correct top surface, but inspection of the evaluated triangles found coincident, opposite-facing facets. The SolidCraft OBJ had consistent winding there. During cleanup Blender's `dissolve_limit` with boundary dissolution had collapsed vertices around the drilled regions. Keeping the boundary vertices removed the sliver in the 512-sample crop. The [casting check](../art/cfx/check_casting.py) now checks triangle orientation on both flat faces of the bell, hitch table and pin field. It failed on the original studio and passed on the rebuilt one.

The first outlines mirrored the visible surface of the key. Tracing the reflections back through the fallboard showed that the black keys conceal more of the naturals from the virtual eye. In particular, the A0 reflection spilled onto A♯0 and the treble scroll hid parts of the last keys in Side. The two sets of outlines now use separate sightlines. A dense trial of the two open views hit the correct key or the intervening brass at every sampled position.

The [overlay check](../art/cfx/check_marks.py) reads the same binary data as the player. With the corrected stage 8 assembly and six Blender workers, 12,312 key and reflection probes passed across the six poses. The check returned the intended wire at 16,258 sample points. These are checks of visible centre lines. They do not measure the gap between adjacent wires on a particular screen. The two raised Front poses expose part of all 243 wires. In Side, the case hides 36 of them. Each closed lid has zero lit spans.

Separately, a scan along the wires at roughly three-pixel intervals found a narrow sightline to the pins when the desk was removed with the lid shut. Stowing the shelf four millimetres lower behind the rail blocked all 81,878 Front and 58,742 Side test rays with the lid shut. The lighting for this Front pose redirects the two large reflections toward the edges of the lid.

With the lid open, sampling each wire three times per projected pixel and refining each change of visibility by bisection reduced the missed samples from 3 to 1 in Front and from 65 to 25 in Side. This test accepted projected spans within 1.5 pixels of the sample. It counted 45,948 visible points in Front and 27,209 in Side. The projection omits isolated slivers shorter than 0.54 pixels in the 4160-pixel image.

The macOS SDK headers for `CGContext`, `CGBitmapContext`, `CGImage`, `CFData` and `NSView` guided pixel alignment, storage lifetime, blend modes and live resizing. The player decodes an embedded image from static storage and retains one display-sized bitmap per visited pose. An offscreen stress test at 1140 × 745 points with all 88 notes held made a single path across the whole harp expensive. Batching paths by note and wire diameter brought the median frame from about 38 to 14 ms on the development Mac with the earlier backgrounds. This test measured drawing to an AppKit bitmap while Blender was running. It did not measure the audio callback.

The final six portraits are 4160 pixels wide. In offscreen Quartz tests at widths of 1300 and 4160 pixels, playing each of the 88 notes individually lit every visible wire for that note and left the other key centres unchanged. After release the image matched the idle frame exactly. With all keys held the Front views reached 243 of 243 visible wires and Side reached 207 of 207. Both closed views stayed unchanged above the reflected keys. Thin strings can fall on the same pixel at smaller scales.

After rendering and building finished, 45 cached frames at 1140 × 745 points gave median offscreen drawing times of 4.81 ms idle, 5.95 ms with a ten-note chord and 12.68 ms with every key held in Front. Side measured 8.84, 11.13 and 13.85 ms respectively. The first uncached draw took 224–243 ms in Front and 133–145 ms in Side. These are local drawing measurements, not input latency. The release bundle contained the six PNGs and their projection files byte for byte.

## 2026-12-22 · Bass foot, hitch table and plate openings

The starting point was `96019d2`. The player supplied a head-on photograph of the installed plate, two gray views of the isolated casting and a marked overhead preview. The isolated views show a forked base where the large bass strut reaches the pin field, a shorter intermediate stay, a diagonal support under the crossing, and an open bass side. The previously supplied overhead photo locates a recessed landing and a row of eight pins in the tail window. The earlier preview had an isolated dark strip and two extra red arcs. The revised felt runs follow the modeled afterlengths. No photograph is embedded in the model.

The player's circled detail of the isolated frame clarified the joint at the tail. The raised crosspiece in `bf8de97` made the whole corner look like an added plate. The replacement opens the upper fork to the rim, curves both rib ends down independently and lowers the web between them. An 11 mm pocket in the bell receives the first eight hitch pins. The [surface probes](../art/cfx/check_casting.py) check the exposed brow, the opening and both roots. The modeled roots extend 2.4 mm into the bell to keep a gap from appearing at the seam. The surfaces remain separate meshes.

The [survey](../art/cfx/drawing.py) estimates the flared sections from these views. The shape between visible edges, the bore sizes, the precise height of the ledges and the finish are visual estimates. The gray preview is a lighting aid. There is no assumption about the factory coating. Development used the installed SolidCraft modeling and command-script references and Blender 5.3.1 API documentation for tessellation, section cuts and evaluated meshes.

[Rebuild checks](../art/cfx/CHECKS.md) cover the solid model and the evaluated surface separately. Apple Model I/O and Blender each loaded 17 meshes for the isolated casting, 453 for the uncovered instrument and 538 for the full model. The regenerated camera masks expose some portion of 88 courses from the front and 75 from the side in both raised lid positions. Neither closed view has exposed wires. These changes affect the visual representation only.

## 2026-12-22 · Fallboard reflections and live camera angles

The player's additional photograph shows a clear, darker image of the keys on the vertical panel above the red felt. The previous model shared the desk's satin shader with that panel. The [studio](../art/cfx/studio.py) now gives the fallboard a separate polished black surface with roughness 0.042 and coat roughness 0.027. These are visual choices from the photograph. The picture itself is not part of the assets.

The [camera and projection script](../art/cfx/views.py) mirrors the lit key geometry about the 177 mm fallboard plane. Visibility checks use Blender's local Scene.ray_cast API against evaluated geometry. A hidden string stays dark behind the frame or rim. The front view leaves 87 of 88 courses at least partly visible with the lid open, and 86 halfway up. The side view exposes 74 in either position. All 88 key outlines and reflections remain active with the lid closed.

Offscreen AppKit checks exercised held MIDI chords in all six views and the front view at several window sizes. A transport test switches angles during MIDI file playback with a note and sustain held. The visual camera is separate from the pickup setting and does not change the synthesis engine.

## 2026-12-22 · Casting, keyboard and pedal revision

The three supplied photographs show an overhead plan, the elevated view across the keyboard and a low treble-side portrait. Starting from `726bf7c`, the first model had an overly broad keybed front and separate-looking stiffeners. Yamaha's [CFX specifications](https://uk.yamaha.com/en/musical-instruments/pianos/products/grand-pianos/cfx-02/specs.html) and [2022 design notes](https://www.yamaha.com/en/news_release/2022/22030201/) informed the envelope, white key finish and ebony grain. The unperforated music desk and omission of all emblems follow the player's preferences. No third-party models, images or textures are bundled.

On the overhead image, the natural keys span pixels 83–509 of the front at 29–557 on row 975. On the elevated image they span 345–1127 of 245–1218 on row 1261. The apparent widths are 80.72% and 80.39%. Each comparison uses a single row to limit perspective bias. The front now steps in from the rim and the modeled keyboard spans 80.45%, up from about 76.3%. The revised sharps have inclined noses and flared feet. The white keys have separate lips and a softer front grain.

[Survey coordinates](../art/cfx/drawing.py) define the bell perimeter, eight graduated ports, a blind seat, and a continuous branching upper frame. The raised edge follows the same curved boundaries through the junctions. The string banks cross on separate levels. Pedal projection fell from 204 to 128 mm. The music rest has a 12 mm crown. The geometry follows the photographs visually. The estimated dimensions, damping layout, materials and hardware do not establish a factory scale or a specific production year.

The [native tests](../art/cfx/CHECKS.md) returned 902 closed solids and 307 fully constrained sketches, with no interferences or unchecked pairs. The width and pitch checks include each of the 88 keys. Both Blender and Apple Model I/O loaded all 570 meshes in the complete USDZ and 485 in the uncovered study. The application and synthesis engine are unchanged.

## 2026-12-22 · Concert grand visual study

The [CFX specifications](https://usa.yamaha.com/musical-instruments/pianos/products/grand-pianos/cfx-02/specs.html) provided the 1,600 × 2,750 × 1,030 mm case envelope. The [2022 design announcement](https://www.yamaha.com/en/news_release/2022/22030201/) and product photographs informed the swept cheek, treble waist and reflective interior. A solid music desk and blank surfaces follow the requested design. The string scale, rib paths, wall thicknesses, hardware and finish are visual estimates. The study uses original geometry and procedural materials.

The [model and reproduction notes](../art/cfx/README.md) include the SolidCraft source and the offline studio. The native audit returned zero overlaps and no unchecked pairs. Varying KeybedThickness from 45 to 43 mm moved the lower surface from 615 to 617 mm with the top fixed at 660 mm. Restoring the original drawing returned all 867 closed solids. Blender and Apple Model I/O each loaded 508 meshes from the portable version. This review leaves the published app artwork and acoustic model alone.

## 2026-12-22 · Live MIDI file playback

The [Standard MIDI Files specification](https://midi.org/standard-midi-files-specification) and [file format notes](https://museinfo.sapp.org/doc/formats/midifile/) informed the track reader, variable-length deltas, tempo map and timecode handling. For file drops and selection, see Apple's [NSDraggingDestination](https://developer.apple.com/documentation/appkit/nsdraggingdestination) and the local macOS SDK headers for NSDragging, NSPasteboard, NSView, NSSavePanel and UTCoreTypes. CTLine.h documents the truncation token used for long filenames. No external MIDI library or music file is bundled.

Starting from `8d1e472`, the test performance was the local `Pirates.mid` reconstruction. An offscreen AppKit test passed its file URL through a separate pasteboard and invoked the view's drag methods. At 2.955 seconds, the keyboard showed MIDI notes 38, 50, 53, 57 and 62 with sustain. The complete offline run reached 19 simultaneous held keys, produced finite output and cleared the keys and pedals. This checks the native destination with a test sender. It does not exercise dragging with Finder.

The first full silent Core Audio run missed deadlines during the bass passage near 0:55. Sampling the release executable on the M1 Pro and inspecting its generated instructions showed that the wire extension loop was shuffling pairs of floats. Separating four-lane slope products from their final sums let the compiler use four-wide arithmetic across the loop. The equations and summation order stayed the same.

For a repeatable stress sequence, seek to 48, 51, 54, 57, 60, 63, 66 and 115 seconds in order and render 282 blocks of 512 frames from each point. Use Player, open lid, hardest felt and Room at zero. A rolling checksum over the stereo float bits matched at all eight checkpoints. In the 54-second excerpt, average block time fell from 10.02 to 9.21 ms against a 10.67 ms budget. Separate trials of skipping unused axial products, combining the two damper projections and aligning mode storage yielded little further improvement and were left out. Timing varies with the build, CPU and concurrent work.

With this change alone, a complete silent run still exceeded the deadline on 189 of 12,362 buffers. Each lift of the pedal restarted the full damping interval on every previously struck key. Frequent pedal changes could keep dozens of old strikes in the expensive full simulation. The revised [damper retirement rule](model.md#what-the-solver-computes) counts only fully seated contact since the last strike and requires a continuous 150 ms final contact. A trial without that final interval changed more of the signal.

To compare repeated pedaling, the second test used 282 blocks each at 2, 16, 24, 34, 42, 48, 51, 54, 57, 60, 63, 66, 80, 92, 100, 115, 118 and 121 seconds without resetting the piano between jumps. The 54-second excerpt fell from 9.62 to 5.61 ms per buffer. The RMS difference across these 18 excerpts was −56.76 dBFS, 38.26 dB below the original performance. This measures a change in the simulated tails. It does not establish inaudibility or accuracy against a real piano. The checksums above refer only to the arithmetic optimization.

The final [silent Core Audio test](../README.md#build-and-test) played the entire 131.840 s file in 131.902 s of wall time, including the polling interval. All 12,363 callbacks met their deadlines. The slowest took 10.227 ms. The test checked that all keys and pedals were released at the end. Output was silenced after synthesis and before returning to the audio device. This is one run on the development Mac at 100% speed.

## Earlier investigations

- [Simulation audit](audit.md) and [physical references](model.md#physical-references) cover hammer contact, the bridge, unisons, axial motion and radiation. The [solver description](model.md#what-the-solver-computes) links the model to further reading.
- [Bass transition](model.md#balance-at-the-wound-bass-break), [short treble strings](model.md#short-treble-strings) and [repeat strikes](model.md#repeated-notes-and-touch) document calibrations at those revisions.
- [Dry strikes](model.md#single-notes-at-the-bench), [action balance](model.md#action-balance-at-the-player) and [listening notes](progress.md#playing-from-the-bench) cover the earlier attack, release and undamped decay work. Older measurements refer to the versions described in those sections.

## 2026-12-22 · Upper-register touch and decay

Baseline `fd465f1`. At the bench, the highest notes stood out too easily and sounded plucked. The bass was a strength. The possible weakness in the middle was less certain. The two quiet strikes in the player's message had a strong component near 2.66 kHz, close to stretched E7. Use that pitch as a listening clue. The recording does not establish the MIDI velocity, playback gain or original sound pressure.

### Evidence and limits

- [Qu et al., ISMIR 2022, §§3 and 4.3](https://archives.ismir.net/ismir2022/paper/000112.pdf) recorded all pitches and velocities on two Yamaha Disklaviers with a fixed microphone, 300 ms holds and 1.3 s clips. Listeners compared nine pitches with A4. The grand in an anechoic chamber generally needed more velocity at higher pitches for comparable loudness. Results differed on the upright in a room. This informed the direction of the change. We did not obtain a controlled CFX recording or use their audio.
- [Goebl, 2003, Fig. 2.11](https://iwk.mdw.ac.at/goebl/papers/Goebl2003-Dissertation.pdf#page=44) compares peak pressure with hammer velocity by key. [Goebl and Bresin, Fig. 7](https://iwk.mdw.ac.at/goebl/papers/Goebl-Bresin_JASA2003_reproAccuracy.pdf#page=7) illustrates the mapping between MIDI and motion. Use equal MIDI velocities as reproducible inputs. They do not guarantee equal finger force, hammer speed or loudness.
- [University of Iowa, Steinway B](https://theremin.music.uiowa.edu/MISpiano.html) and [recording notes and usage terms](https://theremin.music.uiowa.edu/MIS.html). Compared isolated pp, mf and ff recordings on MIDI 84, 88, 89, 91, 93, 94, 96, 98, 100, 103 and 108. Auditioned selected pairs at similar early levels to hear the strike separately from level differences. The dynamics are performance markings. No mapping to an exact MIDI value is assumed. No reference recordings are packaged with openPS.
- [Yamaha on the front and rear duplex](https://www.yamaha.com/en/musical_instrument_guide/piano/mechanism/mechanism004.html) describes resonating segments beyond the speaking length. [Pfeifle, ASA presentation 4pMUa5](https://acousticalsociety.org/wp-content/uploads/2018/02/HI_full_program.pdf#page=410) discusses measurements of front duplex motion. Dimensions and offsets below are model estimates.
- Other libraries screened included [MAPS](https://zenodo.org/records/18160555) and [FreePats](https://freepats.zenvoid.org/Piano/acoustic-grand-piano.html). Neither was used for measurements or playback.

### Repeat the measurements

```sh
cargo run --release --offline --example diagnose -- --balance > target/balance.csv
cargo run --release --offline --example diagnose -- --releases
```

The first command produces 792 rows. Each row starts with a silent instrument, no pedals, Player, lid open, Room 0%, hardest felt and Volume 76%. It holds the key for 425 ms at 48 kHz. The six levels in dBFS are 10 log10 of the mean squared sample across both channels, referenced to amplitude 1. Column suffixes give the start and exclusive end in milliseconds from note-on. No per-note gain, room tail or release contributes. Compare matching key and velocity rows. To check ringing independently of level, subtract the 10–70 ms value from the later windows. The second command checks response after key release separately.

The acoustic comparison uses a different alignment. Locate the first 2 ms at least a tenth of the peak 10 ms RMS in the first second. Compare 70–190 and 180–300 ms against 8–70 ms from that point. E7 at velocity 70 in the baseline changed by +0.2 and −2.6 dB. The recorded mf E7 changed by −10.8 and −15.8 dB. Microphones, room, voicing and player differ. These are clues to the shape of the sound, not targets for a gain curve.

### What changed

[Raw paired measurements](research/2026-12-22-balance.csv) compare `fd465f1` with `5e0180e`. The diagnostic was added in `42fbb0f`, before any sound changes. Its engine reproduces the baseline. For a repeat, run the same command at `42fbb0f` and `5e0180e` and join by MIDI note and velocity. The revised release build matched the independent offline render to the printed 0.001 dB precision.

The table gives median **per-key changes** in stereo RMS from 10 to 125 ms in dB. Subtract each note's earlier level before taking the median. These figures describe the waveform, not a listener's loudness rating.

| Register | v40 | v70 | v96 | v112 | v127 |
|---|---:|---:|---:|---:|---:|
| A0–E3 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| C4–C5 | +0.74 | +0.74 | +0.58 | +0.34 | 0.00 |
| C6–E6 | −2.43 | −2.30 | −1.64 | −1.08 | −0.33 |
| F6–C8, undamped | −3.32 | −3.67 | −3.03 | −1.66 | −0.24 |
| C7–C8 | −3.78 | −3.85 | −2.91 | −1.63 | −0.25 |
| E7 alone | −5.47 | −5.64 | −4.72 | −2.78 | 0.00 |

- The median 70-to-127 range from C7 to C8 went from 13.30 to 16.43 dB. On the full 1–127 sweep, the first velocity reaching each note's previous v70 level ranged from 84 to 93, with a median of 87. E7 reached that level at 93. Use these numbers for the engine input. A saved controller curve can change what raw velocity reaches it.
- On E7 at v70 the 70–190 ms level relative to 10–70 ms changed from +0.30 to −4.08 dB. The 180–300 ms level went from −2.43 to −7.74 dB. With the acoustic onset alignment above, the new E7 figures are −4.2 and −7.8 dB. Some of the clear, bell-like pitch remains. The early fade in the Iowa recording is stronger.
- At v70 the largest single step between adjacent keys from C7 to C8 in the new model is about 4.7 dB, from E7 to F7. Over all nine velocities the largest step in MIDI 84–108 fell from 5.79 to 4.68 dB. Preserve individual variation and check the transition by ear.
- Across all nine velocities the largest change in the 10–125 ms levels through E3 was 0.001 dB at the precision shown. The shared resonators allow minute differences even though bass hammer regulation is unchanged.

### Trials and decisions

1. **Touch alone.** Explored the transfer from MIDI velocity to hammer speed without touching the master, controller curve or output equalization. In `33fa162` the median of the per-key changes at v70 in the top octave was −3.69 dB, but E7 still held level into the second window. The first middle-register lift started above C3. A partial-pedal check showed residual contact on E3 after one second. Moving the start to E3 restored full clearance without changing damper code or relaxing the test.
2. **Hammer and case.** Varied contact width, crown stiffness, strike position, mass, shank transfer, key stop and rail reaction independently. In isolation, moving the contact point changed the second partial more than the early decay. Heavy case excitation obscured the octave on soft D7. The selected wider footprint and response of the mounts to compression let the impact come through while preserving pitch. Stronger variants shortened C8 too far or gave the hardest strokes an intrusive knock.
3. **Bearings and duplex.** Tried changing bridge leverage, local compliance, pin mobility, capo mobility, unison width, duplex damping and the offsets of the front lengths. Broad increases in loss cut D7 and C8 short. An extra frame resonance exaggerated E7 and was dropped. Two front segments on the E4 and F4 courses had uncoupled first modes at 2662.3 and 2663.7 Hz. Their motion reaches the played note through the shared frame. Reducing the coefficient tying front lengths to rear pin offsets from −0.52 to −0.05 moved those modes to 2708.1 and 2684.3 Hz. The speaking pitches and within-unison stagger remain unchanged. Other nearby sympathetic modes remain active.
4. **Control.** With otherwise identical candidate hammer and bridge settings at v70, retaining the old duplex offsets gave an E7 change of −0.2 dB in the 70–190 ms window. Reducing the common offset to a tenth gave −4.0 dB. This led to the new offset and a modest rise in shared local loss at the short end. The [model notes](model.md#touch-across-the-keyboard) give the actual settings.
5. **Listening.** Auditioned the two versions at one fixed gain per pair. Used six separate strikes from C7 to C8 at 70, E7 at 46, 70, 94 and 116, two fast runs at 68 and 93, chords spanning bass and melody at 70 and the same 1,363-note Blackwake performance. No added room, samples or recorded attacks. The change is easiest to hear in single strikes and the descending end of each run.

### Cross-checks and limitations

- Swept MIDI 89–108 with Room off in Player, Strings and Hall, both lid extremes, felt 0%, 50% and 100%, and velocities 40, 70 and 112. At 70, median top-octave changes across lid and felt were −3.77, −3.84 and −3.66 dB respectively. The reduction in the initial ring on E7 was most apparent at the bench.
- All 88 notes grew between successive values of the nine-velocity sweep. A denser check used every nonzero velocity from C7 to C8. C7 has five small reversals at 117, 119, 121, 123 and 125, at most 0.394 dB. The previous version had four on C7, at most 0.405 dB, plus one on E7. Other notes in this octave increased at each step in the new version. No per-key gain correction was used.
- Rechecked the previous release work. At velocity 79, 100 ms held and release 64, the MIDI 61–88 median at 100–140 ms after release changed from −7.3 to −7.4 dB relative to the last 40 ms held. At velocity 102, the undamped MIDI 89–100 median at 365–425 ms went from −12.3 to −12.9 dB relative to 10–70 ms.
- A separate comparison file plays MIDI 21–108 ascending, all at 70, held for 300 ms, release velocity 64 and a one-second gap. It leaves the instrument alive between notes. The diagnostic resets each note. Both checks can be performed without setting up a second piano.
- Two dry Player timing runs on the development Mac at 128 frames per block and 48 kHz had no late blocks for 8, 20 or 40 simultaneous strikes. With all 88 held under sustain, three of 375 blocks exceeded 2.67 ms in each run. The baseline also exceeded budget under this extreme load. The standard timing example, which includes a separate 38% Room stress run, also showed occasional late blocks at high polyphony. These are offline timing checks. The separate silent native callback test recorded 8,192 frames.
