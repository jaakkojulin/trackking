# Keys and mouse

Press **F1** in the app for this list on screen.

## Screens and transport

| Key | Action |
|---|---|
| F1 · F2 · F3 | Help · Pattern editor · Instruments |
| F4 (or F11) | Order list and song settings |
| F12 | Setup: themes, audio device, MIDI |
| F5 / Shift-F5 | Play song / from the order cursor (or P in the order list) |
| F6 / F7 | Play pattern / from the cursor row |
| F8 | Stop (also sends MIDI panic) |
| Ctrl-P · Ctrl-L | Play/pause song (resumes where it paused) · Loop pattern |
| Ctrl-→ · Ctrl-← (or } · {) | While the song plays: skip to the next · previous order |
| Ctrl-F | Follow playback on/off |

## Files and editing

| Key | Action |
|---|---|
| Ctrl-S · F10 | Save · Save as |
| Ctrl-O · F9 | Load song |
| Ctrl-E | Export WAV, FLAC or a Csound score (.csd) |
| Ctrl-N · Ctrl-Q | New song · Quit |
| Ctrl-Z · Ctrl-Y | Undo · Redo |
| Ctrl-B | Preset picker for the current instrument slot (any screen): ◂ ▸ category, PgUp/PgDn group, ▴ ▾ preset |
| Ctrl-W | Save the current instrument as a user preset |

## Pattern editor (F2)

| Key | Action |
|---|---|
| `Z S X D C V G B H N J M , L` | Notes, lower octave |
| `Q 2 W 3 E R 5 T 6 Y 7 U I 9 O 0 P` | Notes, upper octave |
| `1` · `` ` `` | Note cut `^^^` · Note off `===` |
| `.` | Clear field |
| `*` `/` | Octave up / down |
| `<` `>` (or `[` `]`) | Previous / next instrument |
| `+` `-` | Next / previous pattern |
| Space | Toggle edit mode |
| Enter | Pick the instrument from the cell under the cursor |
| Ins · Del · Backspace | Insert row · Delete row · Clear and move up |
| Tab · Shift-Tab | Next / previous channel |
| Shift + arrows | Select a block |
| Alt-B · Alt-E · Alt-L | Mark block start · end · whole channel |
| Ctrl-C · Ctrl-X · Ctrl-V | Copy · Cut · Paste (also Alt-C / Alt-Z / Alt-P) |
| Alt-Q · Alt-A | Transpose the selection ±1 semitone (Shift = octave) |
| Alt/Ctrl-F9 · Alt/Ctrl-F10 | Mute · Solo the channel |

To name a channel ("Kick", "Lead"), put the pattern cursor on it, open the song settings (F4),
pick **Channel name** and press Enter. The name shows over the channel's column.

## Instruments (F3)

| Key | Action |
|---|---|
| Tab | Switch between the list and the parameters |
| ◂ ▸ (Shift = coarse) | Adjust the selected parameter |
| Ctrl-L | Load a sample into the slot |
| Ctrl-D · Del | Duplicate · Clear the slot |
| Piano keys | Play the instrument |

## Mouse

Everything works from the keyboard, and the mouse works too:

- **Footer**: click F1–F12 to switch screens, or F5 Play, F6 Pat, F8 Stop, ^S Save, ^E Export, ^Q Quit.
- **Pattern**: click a cell to move the cursor there, to the exact column. Drag, or Shift-click, to
  select a block. The wheel scrolls rows; Shift+wheel or a horizontal scroll moves between channels.
  Right-click a channel to mute it (Shift+right-click solos); double-clicking a channel header also
  mutes it.
- **Instruments**: click an instrument to select it; double-click opens the preset picker. Click or
  drag a slider to set it, click `◂`/`▸` to step a choice, or use the wheel over a value to nudge it
  (Shift = coarse). A click-and-drag or a quick run of wheel ticks is a single undo step.
- **Song and setup**: click an order (double-click edits that pattern) or a song setting (click
  `◂`/`▸` or use the wheel). Double-click a setup item to apply it.
- **Dialogs**: click a preset to audition it and double-click to use it; double-click files in the
  browser. The hint lines (Enter / Esc / Y …) are buttons, and clicking outside a dialog cancels it.

While the app has the mouse, hold Shift (iTerm2, most Linux terminals) or Option (Terminal.app) to
select text the usual way.

## Terminal tips

- On macOS, turn on "Use Option as Meta key" in your terminal to get the Alt shortcuts. On laptops
  the F-keys may need `fn`.
- In kitty, WezTerm and Ghostty, key-release events give exact note lengths when you play notes;
  other terminals release them after 0.7 s.
