# Preferences and custom theme

Ledger reads `prefs.toml` from the Ledger data directory. On first run it creates
a template file there. Edit it; colors reload automatically, and `zoom` is persisted across sessions.

Data directory examples:

- Linux: `~/.local/share/Ledger/prefs.toml`
- macOS: `~/Library/Application Support/com.ledger.Ledger/prefs.toml`
- Windows: `%APPDATA%\ledger\Ledger\prefs.toml`

All keys are optional; unspecified values fall back to the built-in ink/amber
theme. Unknown keys are ignored. The schema is intentionally small and stable.

## Zoom

```toml
zoom = 115
```

`zoom` is clamped to `80..=300`, persisted across sessions, and updated
automatically by the sidebar zoom controls.

Keyboard shortcuts: **Ctrl/Cmd + +** or **Ctrl/Cmd + =** zoom in,
**Ctrl/Cmd + -** zoom out, **Ctrl/Cmd + 0** reset (numpad keys work too).

## Colors

```toml
[colors]
bg = "#0F1115"
surface = "#161A22"
surface_alt = "#1E2430"
input_bg = "#090B0F"
sidebar = "#090B0F"
sidebar_text = "#E8ECF2"
sidebar_muted = "#6B778C"
sidebar_active = "#1E2430"
border = "#2A3140"
border_hi = "#3A4356"
text = "#E8ECF2"
muted = "#A9B4C4"
faint = "#6B778C"
primary = "#F5A524"
primary_hi = "#FFB84D"
primary_text = "#1A1208"
primary_soft = "#F5A52428"
success = "#34D399"
success_soft = "#34D39924"
warning = "#FBBF24"
warning_soft = "#FBBF2424"
danger = "#F87171"
danger_soft = "#F8717121"
```

Color formats: `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, `rgb(r,g,b)`,
`rgba(r,g,b,a)`, `transparent`, `black`, `white`, `{ r=, g=, b=, a= }`.
`[palette]` is accepted as an alias for `[colors]`.

There are no per-element overrides. Widget appearance is derived from these
stable color tokens and the built-in styles.
