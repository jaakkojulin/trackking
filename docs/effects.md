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

To gate a note longer than one row, put a note cut (`1`) on a later row; `SCx` only cuts within
its own row.

## Delay and reverb

Each song has a tempo-synced stereo ping-pong **delay** and a **reverb**. Set them in the song
settings (F4): delay time in rows, feedback, tone and level; reverb size, damping and level. Each
instrument decides how much it sends to them with its **Delay send** and **Reverb send**
parameters (F3). Factory presets come with sensible sends.
