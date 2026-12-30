# Player guide

[openPS](../README.md) · [Pianos](#four-pianos) · [MIDI files](#play-a-midi-file) · [Recording](#record-a-take) · [MIDI keyboard](#adjust-a-sensitive-midi-keyboard) · [Sound](#listening-position)

## Play a chord

openPS sends stereo audio to the default audio output on your computer. The **Volume** control changes only the output of openPS.

1. Open openPS.
2. Press **A**, **D**, and **G** together. You hear a C major chord.
3. Hold down **Space**.
4. Release the three letter keys. The chord continues to sound.
5. Release **Space**. The dampers decrease the vibration of the strings.

If a note continues to sound unexpectedly, press **Escape**. This stops playback and clears all notes, pedal positions, and room reflections.

## Four pianos

Click a piano on the left. The app saves the choice.

| Piano | Keys | Character of the model |
|---|---:|---|
| **Steinway** D-274 | 88 | Stiffer bass strings and lighter strings above. The upper partials fade sooner. |
| **Yamaha** CFX | 88 | The reference model, clear and brilliant. |
| **Fazioli** F278 | 88 | A pure, slowly fading middle range. |
| **Bösendorfer** 290 Imperial | 97 | Warm, with a strong fundamental. The nine additional bass keys are black and go down to C0. |

A change of piano stops the notes that sound. All other settings stay the same.

## Keyboard and mouse

The shortcuts use physical key positions. The table shows the labels on a US keyboard. On Windows, the app shows the labels of the active keyboard layout.

| Key | Function |
|---|---|
| `A W S E D F T G Y H U J K O L P ; '` | Play successive semitones. Initially, **A** plays middle C (C4). |
| **Z** or **←** | Move down one octave. |
| **X** or **→** | Move up one octave. |
| **↑** or **↓** | Increase or decrease the velocity for the computer keyboard. |
| **C**, **V**, **Space** | Operate the soft, sostenuto, and sustain pedals, respectively. |
| **R** | Start or stop a recording. |
| **Command-O**, or **Ctrl-O** on Windows | Open a MIDI file. Playback starts immediately. |
| **Return** | Pause or continue playback. After the last note, start again from the beginning. |
| **Escape** | Stop all sound and playback. |
| **/** | Show the control guide. |
| **Command-Q**, or **Alt-F4** on Windows | Close openPS. |

Only notes from A0 to C8 can sound, or from C0 on the Bösendorfer. At the limits of the keyboard, some shortcuts have no effect.

To play a note, click a key. For a louder note, click near the front edge. To play successive notes, drag across the keys.

To increase a dial setting, drag up or to the right.

## Camera angle

| View | Keyboard |
|---|---|
| **Side** | A separate keyboard below the piano shows the shortcuts. |
| **Front** | The view hides the separate keyboard. Play directly on the piano keys. |

You can change the view during a performance. The camera angle has no effect on the sound.

Each active key shows a light. With the lid open or half open, you can see up to three illuminated strings for each note. The closed lid hides all the strings.

The cameras are fixed. If the graphics processor needs too long for a picture, the app draws the piano with less detail.

## Play a MIDI file

To include the first note in a recording, [start the recording](#record-a-take) before you open the file.

1. Drag one `.mid` or `.midi` file into the window. Alternatively, click **Open MIDI** and select a file.
2. Check that the keys and pedals move during playback.
3. If necessary, use the controls in the table.

| Task | Procedure |
|---|---|
| Change the playback position | Drag the marker on the timeline. The times refer to the original file. |
| Change the speed | Click **−** or **+**. Each click changes the speed by 5 percentage points. |
| Go back to the original speed | Click the percentage. |
| Pause or continue | Press **Return**. |
| Go back to the start | Click **Stop**. This releases only the keys and pedals that the file controls. |

The speed range is 50% to 150%. The pitch stays the same. You can play with the file and record both performances together.

After a pause or a change of position, openPS restores the pedal positions. It strikes the notes that the file holds at that position. It cannot restore residual vibration from earlier notes.

### File requirements

- Use Standard MIDI File format 0 or 1.
- Use a file of 32 MiB or less.
- Include at least one playable note from A0 to C8.

All tracks and channels use the same piano. This includes percussion notes in the piano range. The player uses the tempo changes, note velocities, and three pedal controls in the file. It ignores instrument changes, pitch bend, and other expression controls.

If the file does not open, check its format, size, and note range. The previous file stays available after a file error.

If **Too many simultaneous events** appears, check for duplicate tracks or repeated pedal messages. The player permits a maximum of 512 output events in any 10 ms interval. Remove unnecessary events from a copy of the file. Then open the copy.

## Record a take

A take is one stereo WAV file. It includes the piano sound and all changes to **Volume**, **Listening position**, **Lid position**, **Room**, and the pedals. The microphone, other applications, and the speaker volume have no effect on the recording.

1. Make sure that you have approximately 17.3 MB of free disk space for each minute.
2. Press **R** or click **Record** next to the pedals.
3. Make sure that the red timer starts.
4. Play the performance.
5. Wait until the last note fades.
6. Press **R** again or click **Stop** next to the timer.
7. Click the gold take number to show the file in Finder or Explorer.

Before the first recording, **Takes** opens the folder. The first file name is usually `~/Music/openPS/openPS Take 001.wav`. Each new take has a different number. A normal application exit also completes the recording.

The recording format is 48 kHz, 24-bit stereo PCM. Recording stops near the 4 GiB limit after approximately 4 hours and 8 minutes.

| Message | Result | Action |
|---|---|---|
| **Disk too slow** | The audio buffer became full after a delay of approximately 5 seconds. The folder contains the completed part of the take. | Check the saved audio before you record again. |
| **Save failed** | The file can be incomplete or missing. | Check the free disk space and write access to the Music folder. Start a new take. |

## Adjust a sensitive MIDI keyboard

1. Connect the MIDI keyboard to your Mac. You can do this while openPS operates.
2. Play some notes.
3. Compare the two velocities in **MIDI in → out**.
4. For a softer response, drag the **MIDI curve** graph down or to the left.
5. For a louder response, drag the graph up or to the right.
6. Release the mouse button to save the setting.

At **50% softer**, an input velocity of 64 gives a hammer velocity value of 48. The percentage specifies the curve shape. It does not specify a decrease in volume.

The graph uses the last input velocity. Before the first note, it uses 64. To restore the linear curve, click **Reset**.

All connected MIDI keyboards use the same setting in `~/Library/Application Support/openPS/midi-curve`. On Windows, the file is `%APPDATA%\openPS\midi-curve`. The curve changes only live MIDI Note On velocities. It keeps the minimum and maximum velocities. It has no effect on files, releases, pedals, the mouse, or the computer keyboard.

## Playing dynamics

**Hammer felt** changes the resistance of the felt during a strike. **MIDI curve** changes the input velocity before the simulation calculates the strike.

To hear the [effect of velocity in the upper register](model.md#touch-across-the-keyboard), use this procedure.

1. Select **Player**.
2. Open the lid.
3. Set **Room** to **0%**.
4. Play E7 at MIDI velocities 46, 70, 94, and 116. Let each note fade before the next strike.
5. Compare the initial sound of each note with the sound that continues after the strike.

For results for all 88 keys, see the [measurement record](research.md#what-changed).

## Open strings

A string without its damper answers other notes. To hear this without the pedal, use this procedure.

1. Press and hold G slowly, so that it does not sound.
2. Strike the C below it and release it.
3. Listen to the G. Its string continues to sound.

The answer is strongest when the two notes have a partial in common, as in a fifth or an octave.

## Listening position

To compare positions, hold a chord. Select each position below **Lid position** in turn.

| Position | Sound |
|---|---|
| **Player** | At the bench, you hear the soundboard, rim, and lid. The case reduces the sound from the hammer rail. |
| **Strings** | Two receivers above the strings give a wide stereo image. The direct sound stays clear with the lid closed. |
| **Hall** | Two receivers approximately 4 m away give a narrower stereo image and a softer initial sound. |
| **Free** | You choose the place. A plan of the room appears. Drag the head to the place where you want to listen. |

In **Free**, the plan shows an area of 8 by 9 metres from above, with the keyboard at the bottom. The head always looks towards the tail of the piano. Thus, if you put it to the right of the piano, the piano is louder in your left ear. More distance makes the sound quieter and gives the reflections of the room a larger part. Increase **Room** to hear more of them. An open lid sends the high frequencies to the right. On the left, behind the lid, the sound is darker. If you put the head above the strings, you hear the sound inside the piano. You can move the head while notes sound.

The application starts with **Player**, an open lid, **Hammer felt** at **Balanced**, and **Room** at **22%**.

The three lid positions change the direct sound and the reflections inside the piano. With **Room** at **0%**, you still hear the piano body and lid. Increase **Room** to hear external reflections. At zero, these reflections fade and openPS clears their history.

## Pedal sounds

Hold down a pedal shortcut to operate the pedal. Release the key to release the pedal. To keep a pedal down with the mouse, click it once. Click it again to release it.

| Pedal | Key | MIDI control | Effect |
|---|---|---|---|
| Soft | **C** | CC67 | The hammer shifts and strikes with less speed. |
| Sostenuto | **V** | CC66 | The pedal holds only the notes that you hold when you operate it. |
| Sustain | **Space** | CC64 | The pedal lifts the dampers, including those for subsequent notes. |

The pedal mechanisms can produce sound without a key strike. To hear partial damping, play a low chord with a continuous sustain pedal down. Slowly release the pedal through the middle of its travel. A switch pedal, a shortcut, or a mouse click gives only the two end positions.

## Audio and MIDI

openPS checks for MIDI devices each second. It accepts MIDI notes 21 through 108 on all channels. It also accepts CC120, CC121, and CC123.

All live MIDI devices and channels share the same notes and pedals. If you disconnect one device, openPS releases the MIDI holds for all devices. It keeps the computer keyboard and mouse holds separate.

A Note Off velocity sets the return speed of the key. A Note On message with zero velocity gives a release velocity of 64.

The host uses [CoreMIDI timestamps](https://developer.apple.com/documentation/coremidi/miditimestamp) to keep the time between notes in a chord. This can add one audio buffer of delay. See [MIDI timing](development.md#midi-timing).

## Concert pitch

Drag **Concert pitch** to set A4 from 400 Hz to 480 Hz. Notes that sound glide to the new pitch. Click the value to go back to 440 Hz. The app saves the value.

## Moving parts

The keys, damper heads, hammers and pedals in the picture follow the instrument model. A key lifts its own damper. The sustain pedal lifts all dampers, and a half-pressed pedal lifts them partly. The top 20 notes have no dampers. The polished fallboard shows the reflection of the moving keys.

Select one of three camera angles:

- **Side** shows the full piano.
- **Front** shows the keys, dampers and pedals. Open the lid to see the dampers. Their travel is about three times larger than on a real piano, so that you can see it.
- **Action** is a cutaway without the fallboard and the iron frame. It shows all 88 hammers. A hammer hits its strings, falls back and stays at the backcheck while you hold the key.

When you change **Lid position**, the front leaf folds and the lid turns on its hinge.

## Hammer felt

**Hammer felt** changes the hardness of the hammers and the brightness of the sound. Turn it to the left for a softer, darker sound. Turn it to the right for a brighter sound. The app starts with **Balanced**.
