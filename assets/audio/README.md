# Sound files

The `.wav` files here are synthesized by a script in this repository. They are original
and free to use. The game runs without any of them: an event whose file is missing is
simply silent.

## Changing a sound

Edit its recipe in `src/sound_synth.rs`, then run:

    cargo run --example make_sounds

The script overwrites the eleven `<sound>.wav` files. It never writes or removes numbered
takes, so put your recordings in takes.

## Takes

A sound can have up to eight recordings, its takes: `swing_1` to `swing_8`, each `.wav` or
`.ogg` (for the same number, `.wav` wins). Gaps in the numbering are fine. With at least one
take, only takes play, never the same one twice in a row when there are two or more. With
none, `swing` plays as before, and it also steps in if no take can be loaded. Press F5 in the
running game after adding or removing files.

## Adding recordings

Add only CC0 sounds or your own recordings, and list every added file in the table below.
Good places to look:

- Kenney's RPG Audio and Impact Sounds packs, from <https://kenney.nl/assets> (CC0)
- <https://freesound.org>, with the licence filter set to Creative Commons 0

To turn an MP3 or OGG file into a take (Kenney's RPG Audio is OGG, which plays at normal
pitch only until converted):

    ffmpeg -i in.mp3 -ac 1 -ar 44100 -c:a pcm_s16le swing_1.wav

| File | Source link | Licence |
|---|---|---|
| (none yet) | | |

Sound plays only in a build with audio: `cargo run --features audio`. On Linux that
needs the ALSA development package (`sudo apt-get install -y libasound2-dev`). Without
`--features audio` the game prints one line saying it found these files and plays nothing.

## Expected file names

Each name is `<sound>.wav` (tried first, so delete it to use an `.ogg`) or `<sound>.ogg`. The table is the default
mapping in `data/audio.ron`; copy that file to `assets/audio.ron` to change which event
plays which sound, or to change volumes. The copy replaces the default whole, and F5
reloads it together with the sound files.

Each cue may also set `volume_spread` (0 to 0.5) and `pitch_spread` (0 to 0.2) so that no two
plays sound quite alike; both are 0 when not written. An `assets/audio.ron` copied before they
existed still loads, and plays without variation.

| File | Plays when |
|---|---|
| `jump` | the player jumps |
| `land` | the player lands after a fall |
| `dash` | the player dashes |
| `swing` | the player swings (hit or miss) |
| `hit` | a swing hits an enemy or the boss |
| `enemy_die` | an enemy is defeated |
| `hurt` | the player takes damage |
| `coin` | a coin is collected |
| `pickup` | an item is picked up |
| `room_enter` | the player walks through an exit into another room |
| `boss_defeated` | the boss is defeated |

## Format

16-bit PCM WAV or Ogg Vorbis, mono or stereo. Anything else (MP3, FLAC, more than two
channels) is skipped with a line on the console saying why; it never stops the game.
Pitch variation works only on 16-bit PCM WAV; other files play at normal pitch.
Keep effects short; the same sound can start again before the last one has finished.
