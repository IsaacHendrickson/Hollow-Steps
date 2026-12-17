# Sound files

The `.wav` files here are synthesized by a script in this repository. They are original
and free to use. The game runs without any of them: an event whose file is missing is
simply silent.

## Changing a sound

Edit its recipe in `src/sound_synth.rs`, then run:

    cargo run --example make_sounds

Your own recordings can replace any file: save it here as `<sound>.wav` under the same
name. Use only sounds you made or have the right to use. Running the script again
overwrites all eleven `.wav` files, your recordings included.

Sound plays only in a build with audio: `cargo run --features audio`. On Linux that
needs the ALSA development package (`sudo apt-get install -y libasound2-dev`). Without
`--features audio` the game prints one line saying it found these files and plays nothing.

## Expected file names

Each name is `<sound>.wav` (tried first, so delete it to use an `.ogg`) or `<sound>.ogg`. The table is the default
mapping in `data/audio.ron`; copy that file to `assets/audio.ron` to change which event
plays which sound, or to change volumes. The copy replaces the default whole, and F5
reloads it together with the sound files.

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
Keep effects short; the same sound can start again before the last one has finished.
