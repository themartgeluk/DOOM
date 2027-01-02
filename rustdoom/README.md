# Rust DOOM port

This is a new Rust implementation effort alongside the original Linux DOOM 1.10
C source. The C implementation remains untouched as the reference for behavior.

## Current status

**This is an early engine foundation, not a playable DOOM port yet.** The Rust
binary currently validates and inspects IWAD/PWAD archives. It does not yet
render a level, process input, play audio, or run the original game loop.

Implemented foundations:

- Classic 16.16 fixed-point multiply and division.
- The classic fixed-division overflow guard.
- Bounds-checked IWAD/PWAD header and directory parsing.
- Case-insensitive, eight-character lump lookup.
- Reverse lookup order, so later PWAD lumps override earlier entries.
- Unit tests for arithmetic and WAD parsing.

## Build and test

Install stable Rust, then run:

```sh
cargo test
cargo build --release
```

Run the current WAD inspection tool:

```sh
cargo run --release -- /path/to/doom.wad
```

The source port does not bundle commercial game data. Supply a legally obtained
IWAD yourself.

## 1:1 compatibility plan

The port must preserve the original engine's behavior, not merely resemble it.
The C source in `../linuxdoom-1.10` is the reference. Port and test subsystems
in dependency order:

1. WAD loading, endian helpers, zone memory and fixed-point math.
2. Doom data structures, lookup tables, random number generator and thinker
   scheduling.
3. Map loading, BSP traversal, collision, movement and game simulation.
4. Software renderer, palette effects, status bar, automap and menus.
5. Input, timing, audio, demos, save/load and networking.
6. Cross-check deterministic demo playback and gameplay behavior against the
   reference implementation.

A feature is not considered 1:1 until its behavior has been compared with the
reference. Rust being a different language does not automatically make the
whole game faster; performance must be measured after the port is complete.
