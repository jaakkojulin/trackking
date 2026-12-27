# Themes

Pick a theme in **F12 Setup**: Enter applies it, and the choice is remembered. Built in:

- **Miami Night** (default): synthwave neon on deep navy
- **DOS Blue**: classic blue text-mode
- **Amber CRT** and **Green Phosphor**: monochrome monitors
- **Arctic**: cool, muted blue-greys
- **Paper**: light theme

`trackking --theme Arctic` picks one for a session, and `trackking --list-themes` lists them all,
including your own.

Truecolor terminals (iTerm2, WezTerm, kitty, Ghostty, most Linux terminals) show themes exactly;
others get the nearest 256-colour approximation.

## Your own themes

In Setup, choose **Copy the current theme to a file…**. It writes an editable `.theme` file that
lists every colour role with a comment saying what it paints. Edit the colours, then press **r** in
Setup to reload.

Theme files live in `themes/` in the config folder:

- macOS: `~/Library/Application Support/trackking/themes`
- Linux: `~/.config/trackking/themes` (or `$XDG_CONFIG_HOME/trackking/themes`)
- anywhere: `$TRACKKING_CONFIG` overrides the config folder.

A theme file only needs the colours you change:

```text
name = Midnight Mint
base = Arctic          # start from a built-in theme; roles left out keep its colours
accent = #3dffb0
cursor_bg = #3dffb0
note = #a0fff0
```

Colours are `#rrggbb` or `#rgb`. Lines starting with `#` are comments. A file that uses a built-in
theme's name replaces that theme.

## Colour roles

| Role | Paints |
|---|---|
| `bg` | screen background, pattern grid |
| `panel` | panel and box background, header and footer |
| `edge_hi` · `edge_lo` | light and dark bevel edges |
| `text` · `dim` | body text · hints and secondary text |
| `note` · `inst` · `vol` · `fx` | the pattern columns (`note` also colours values, `fx` labels) |
| `rownum` | row numbers |
| `hl_minor` · `hl_major` | beat and bar row highlights |
| `play_bg` | the playing row |
| `cursor_bg` · `cursor_fg` | cursor and selected items |
| `select_bg` | block selection |
| `accent` · `accent2` | titles and headers · active screen, file names, meters |
| `peak` | meter peaks, status messages |
| `muted` | muted channels |
| `gradient_1` – `gradient_3` | title bar and slider gradient |
