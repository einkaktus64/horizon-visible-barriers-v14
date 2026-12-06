# Visible Barriers (Horizon Port)

A port of the [Visible Barriers](https://github.com/AmyMialeeMods/visible-barriers) Minecraft mod for Horizon.

Various tools for Minecraft Mapmaking:
- **Toggle All Visibility** (`B` key) - Makes barrier blocks and other map blocks visible
- **Fullbright** (`N` key) - Emits maximum light level
- **Zoom** (`Z` key) - Hold to zoom in, scroll to adjust zoom level
- **Forced Time** - Commands to set game time
- **Forced Weather** - Commands to set weather conditions

## Project Structure

```
visible barriers/
├── .github/
│   └── workflows/
│       └── build.yml          # GitHub Actions CI/CD workflow
├── horizon-visible-barriers/  # The mod project
│   ├── src/
│   │   ├── lib.rs             # Main mod entry point
│   │   ├── settings.rs        # Settings module
│   │   └── keybinds.rs        # Keybind handling
│   ├── assets/
│   │   └── horizon_visible_barriers/
│   │       ├── icon.png       # Mod icon
│   │       └── lang/
│   │           └── en_us.json # Localization
│   ├── Cargo.toml             # Rust package manifest
│   ├── horizon-mod.toml       # Horizon mod manifest
│   └── README.md              # Mod documentation
└── README.md                  # This file
```

## Building

This mod is built using the Horizon toolchain:

```bash
cd "visible barriers/horizon-visible-barriers"
cargo horizon-mod build
```

The output `.hmod` file will be in the `target/` directory.

## Installation

Install the `.hmod` file using the Horizon launcher (Options > Mods).

## Keybinds

| Key | Action |
|-----|--------|
| B | Toggle All Visibility |
| N | Toggle Fullbright |
| K | Open Config |
| Z | Zoom (hold) |

## Commands

- `/vbtime enable/disable` - Enable/disable forced time
- `/vbtime set <time>` - Set time (0-24000)
- `/vbtime day/noon/night/midnight` - Set specific time
- `/vbgametime enable/disable` - Enable/disable forced game time
- `/vbgametime set <time>` - Set game time
- `/vbweather clear/rain/thunder/unchanged` - Set weather

## Features Ported from Original

| Feature | Status |
|---------|--------|
| Barrier visibility | ✅ |
| Cave air / void air / end portal visibility | ✅ |
| Structure void visibility | ✅ |
| Moving pistons visibility | ✅ |
| Bubble columns visibility | ✅ |
| Nether portals visibility | ✅ |
| Fullbright | ✅ |
| Zoom with scroll | ✅ |
| Forced time | ✅ |
| Forced game time | ✅ |
| Forced weather | ✅ |
| Hide particles | ✅ |
| Config screen | ✅ |

## Source

Original mod: https://github.com/AmyMialeeMods/visible-barriers

This is a port for Horizon: https://playhorizon.dev

## License

LGPL-3.0-or-later