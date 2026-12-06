# Visible Barriers (Horizon Port)

A port of the [Visible Barriers](https://github.com/AmyMialeeMods/visible-barriers) Minecraft mod for Horizon.

Various tools for Minecraft Mapmaking:
- **Toggle All Visibility** (`B` key) - Makes barrier blocks and other map blocks visible
- **Keybind** - Can be changed in Options > Mods

## Building

This mod is built using the Horizon toolchain:

```bash
cargo horizon-mod build
```

The output `.hmod` file will be in the `target/` directory.

## Installation

Install the `.hmod` file using the Horizon launcher (Options > Mods).

## Keybinds

| Key | Action |
|-----|--------|
| B | Toggle All Visibility |

Press the key to toggle barrier/block visibility on and off. The keybind can be reconfigured in the Horizon options menu under Mods > Visible Barriers.

## Features Ported from Original

| Feature | Status |
|---------|--------|
| Barrier visibility | ✅ |
| Cave air / void air / end portal visibility | ✅ |
| Structure void visibility | ✅ |
| Moving pistons visibility | ✅ |
| Bubble columns visibility | ✅ |
| Nether portals visibility | ✅ |
| Hide particles | ✅ |

## Source

Original mod: https://github.com/AmyMialeeMods/visible-barriers

This is a port for Horizon: https://playhorizon.dev

## License

LGPL-3.0-or-later