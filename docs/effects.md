# Effects

## Pattern effect commands

Impulse Tracker style: one effect letter and a two-digit hex parameter per cell. A parameter of
`00` reuses the channel's last value where IT does.

| Effect | Meaning |
|---|---|
| `Axx` | Set speed (ticks per row) |
| `Bxx` | Jump to order `xx` |
| `Cxx` | Break to row `xx` of the next pattern |
| `Dxy` | Volume slide: `Dx0` up, `D0y` down, `DxF`/`DFy` fine |
| `Exx` · `Fxx` | Pitch slide down · up (`EFx`/`FFx` fine, `EEx`/`FEx` extra fine) |
| `Gxx` | Portamento to the note (`G00` keeps sliding) |
| `Hxy` | Vibrato, speed `x`, depth `y` |
| `Jxy` | Arpeggio: note, +`x`, +`y` semitones |
| `Mxx` | Channel volume (00–40) |
| `Oxx` | Sample offset |
| `Qxy` | Retrigger every `y` ticks |
| `Txx` | Set tempo (BPM) |
| `Vxx` | Global volume (00–80) |
| `Xxx` | Panning (00 left – FF right) |
| `S8x` | Panning, coarse |
| `SCx` | Cut the note after `x` ticks (within the row: `x` below the speed) |
| `SDx` | Delay the note by `x` ticks |
| `SEx` | Repeat the row `x` times |
| `Zxx` | Filter cutoff offset, ±4 octaves: `Z00`–`Z80`, `Z40` = neutral |

`Zxx` is made for acid sweeps: write a ramp of Z values down a channel. On a formant filter each
`Z10` step moves one vowel instead (with the instrument's vowel at A: `Z40` A, `Z50` E, `Z60` I,
`Z70` O, `Z80` U), so a robot voice can "speak".

On a drum instrument, `Zxx` below `Z40` closes a low-pass over the whole drum, from fully open at
`Z40` through about 6 kHz at `Z30` and 2 kHz at `Z20` down to about 280 Hz at `Z00`: a break heard
from the next room, opening up as the Z values climb. `Z40` and above leave the drum alone.

To gate a note longer than one row, put a note cut (`1`) on a later row; `SCx` only cuts within
its own row.

## Delay and reverb

Each song has a tempo-synced stereo ping-pong **delay** and a **reverb**. Set them in the song
settings (F4): delay time in rows, feedback, tone and level; reverb size, damping and level. Each
instrument decides how much it sends to them with its **Delay send** and **Reverb send**
parameters (F3). Factory presets come with sensible sends.

## Swing and lag

Swing pushes every second step late, for the shuffle of house, hip-hop and funk. In the song
settings (F4):

- **Swing** sets where the off-beat falls: 50% is straight, 56% a light shuffle, 66% a triplet
  feel, 75% the hardest.
- **Swing unit** is the step that swings: 1 row (16ths, at four rows to a beat) or 2 rows
  (8ths).

Each channel is a player with its own feel:

- **Channel swing** is how much of the song's swing that player uses (100% by default). Keep
  the hats and percussion at 100% and the bass at 0% for a straight bassline under swung hats.
- **Channel lag** sits the player behind the beat by up to 30 ms, like a laid-back drummer or a
  lazy electric piano. Nothing can play early, so to push one part ahead, lag the others.

Swing and lag move whole cells: the note with its volume and effects. A note delayed with
`SDx` also swings. The Csound export plays them at the same times.

## Sidechain duck

The "pumping" of house, trance and EDM: every note of one instrument briefly lowers others,
which then swell back. In the song settings (F4), **Duck trigger** picks the instrument whose
notes start the duck (usually the kick) and **Duck release** is how long the others take to
recover. Each instrument's **Duck** parameter (F3) sets how far it dips: 0 leaves it alone, 1
silences it for a moment. The duck lowers the instrument's delay and reverb sends too.

Notes on a muted channel still trigger the duck, so a silent "ghost" instrument on its own
channel can drive the pump without being heard.
