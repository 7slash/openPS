# Playing openPS

[Back to openPS](../README.md) · [MIDI playback](#play-a-midi-file) · [Recording](#record-a-take) · [MIDI setup](#adjust-a-sensitive-midi-keyboard) · [Listening positions](#listening-position)

## Keyboard and mouse

Press **/** for the in-app guide. The shortcut labels appear on the lower keyboard in **Side** view.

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

## Play a MIDI file

Drop a single `.mid` or `.midi` anywhere in the window, or click **Open MIDI**. The keyboard and pedals show the performance as it plays. You can play along, adjust the piano and record the combined sound. Start recording before opening a file to capture the first note.

Drag the timeline to seek. The times show positions in the original file. Use **−** and **+** to change speed from 50% to 150% in steps of 5 percentage points without changing pitch. Click the percentage to return to 100%. **Stop** rewinds and releases the file's keys and pedals. Keys you hold yourself stay down. On resume or seek, the piano strikes keys still held at the new position and restores the pedals. Earlier ringing strings are not reconstructed.

Standard MIDI File formats 0 and 1 are supported. All tracks and channels play the same piano, including any drum parts within A0–C8. Playback follows the file's tempo changes, velocities, sustain, sostenuto and soft pedal. The live controller curve leaves file velocities unchanged. Instrument changes, pitch bend and other expression controls are ignored. Files over 32 MiB, unsupported timing, excessive event counts and files without playable notes show an error. An unsuccessful load leaves the previous performance available.

## Record a take

Press **R** or click **Record** beside the pedals. The red timer counts recorded audio. Play from a MIDI controller, the computer keyboard or the on-screen keys. Leave time for the last notes to decay, then press **R** again or click **Stop**. Closing the window or quitting normally also finishes the take.

Click the gold **Take 001** label to reveal the file in Finder. **Takes** opens the folder before your first recording. The app creates numbered files such as `~/Music/openPS/openPS Take 001.wav` and never replaces a previous take.

Each take is a 48 kHz, 24-bit stereo WAV of the piano output, including volume, listening position, lid, room and pedal changes. The microphone, other apps and the Mac’s speaker volume are outside this path. For a direct comparison with another piano, record its output separately. Try the same phrase with a few isolated soft, medium and hard attacks before adding pedal.

Allow about 17.3 MB per minute. A take approaching the 4 GiB WAV limit stops after about 4 hours 8 minutes. If the writer falls over five seconds behind, capture stops and **Disk too slow** appears. The completed prefix remains in the folder. **Save failed** means the file could be incomplete or missing. Check free space and access to Music, then start another take.

## Adjust a sensitive MIDI keyboard

Play a few notes and watch **MIDI in → out** in the toolbar. Drag the **MIDI curve** graph down or left for a softer response and up or right for a louder response. Try **50% softer** to start. A strike of 64 will then send 48 to the hammer model. The percentage describes how far the curve is bent, not a fixed reduction in volume. The graph previews the mapping of the most recent incoming velocity as you adjust it. Before the first strike it previews velocity 64.

**Reset** restores the default linear response. The curve applies only to MIDI note-on velocity. It preserves releases, pedal values, minimum and maximum strikes, mouse dynamics and the computer keyboard's velocity control. It is shared across controllers and stored in `~/Library/Application Support/openPS/midi-curve` when you finish dragging.

## Playing dynamics

The [register adjustment](model.md#touch-across-the-keyboard) gives the top octave a wider range between ordinary notes and accents. Try E7 at velocities 46, 70, 94 and 116 with the lid open and Room at zero. Let each sound fade before the next strike. The [measurements and listening notes](research.md#what-changed) include all 88 keys.

Version 0.8 models the bass and long bridges at eight locations. The strings, soundboard and air under the lid push back on each other. Try holding A4 and G5 for five seconds in Strings with Room at zero, then playing a bass octave under the sustain pedal. Repeat a note softly, then at MIDI velocities 95, 110 and 127. The hammer felt spreads under pressure and the action keeps moving between strikes. The felt control changes how the hammer compresses. The MIDI curve sets how easily you reach that range from your controller.

## Camera angle

Choose **Side** for the whole instrument and a separate keyboard with shortcut labels. **Front** hides that keyboard and gives the space to the piano. Click or drag directly on the piano's keys in Front. Strikes near the front edge play louder. Keyboard shortcuts, MIDI playback, recording and pedals work in either view. You can switch cameras while playing. The **Listening position** buttons control the sound.

Held keys light up on the instrument and in the reflection above the keyboard. With the lid open or halfway up, each of a note's one, two or three strings lights along its own visible length. The rim, lid, dampers and braces block the light where they cover a wire. The closed lid hides all of the strings.

## Listening position

Use the three buttons under **Lid position**. Switch while holding a chord to hear the same strings from each position.

| Position | What you hear |
|---|---|
| **Player** (app default) | At the bench, with the hammer rail screened by the case and sound arriving from the board, rim and lid. |
| **Strings** | A wide pair above the strings, inside the lid. The direct sound arrives earlier and stays clear even with the lid closed. |
| **Hall** | A pair about four metres away. A narrower image, a softer attack and stronger reflections when Room is enabled. |

**Room starts at 0%** in all three positions. The dry signal includes the soundboard, case, lid and direct air paths. Turn Room up to enable the simulated room. Returning it to zero fades the reflections out and clears their history. The app opens with **Player**, the lid open and Hammer felt at **100% harder**. Turn Hammer felt back to **Balanced** and select **Strings** to revisit the previous starting sound. The library and offline scores still use balanced felt. The short demo and listening study use Strings, and the concert uses Player.

## Pedal sounds

All three pedal linkages move and excite the case, even if no keys are held. Each damper can touch individual vibrating wires and lift clear again. With a continuous sustain pedal, play a low chord and slowly release the pedal through its middle range. A switch pedal sends only the endpoints, so its physical speed cannot be inferred. The on-screen latches and computer keys also send full strokes.

## Audio and MIDI

The app sends stereo sound to the Mac's default audio output. The volume slider affects only openPS. The three lid positions change the direct sound and the reflected path. Hammer felt changes the strike, and Room sets the contribution of wall reflections.

Plug in a MIDI controller before or during play. The host scans CoreMIDI every second and accepts notes 21–108 on all channels, with independent velocity for each strike. CC64 is continuous sustain, CC66 is sostenuto and CC67 is soft. CC120, 121 and 123 are supported. All MIDI devices and channels share one set of held notes and pedals. Unplugging a device releases the MIDI holds across devices. Keyboard and mouse holds are tracked separately.

Explicit MIDI Note Off velocity sets the key return speed. A zero-velocity Note On uses a neutral release of 64. The live input queue places [timestamped packets](https://developer.apple.com/documentation/coremidi/miditimestamp) from the preceding buffer interval at corresponding frame offsets in the next block. This preserves timing within a chord at the cost of up to one buffer of extra latency. Older events and events without timestamps play at the first available frame in queue order. Future timestamps clamp to the block end. This is a live input path, with no sequencer lookahead.
