# chiprs

[![CI](https://github.com/turbopizza3000/chiprs/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/turbopizza3000/chiprs/actions/workflows/ci.yml)
![Release](https://img.shields.io/github/v/release/turbopizza3000/chiprs)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange.svg)

A CHIP-8 emulator written in Rust, with selectable quirk presets, sound and a
scalable window.

| Pong | Breakout | Space Invaders |
|------|----------|----------------|
| ![Pong](docs/pong.gif) | ![Breakout](docs/breakout.gif) | ![Space Invaders](docs/space_invaders.gif) |

## Features

- Full CHIP-8 instruction set
- Quirk presets for the original COSMAC VIP and for modern ROMs
- Window rendering ([minifb](https://crates.io/crates/minifb)), keyboard input and
  sound ([rodio](https://crates.io/crates/rodio))
- Adjustable CPU speed
- Errors stop the CPU but keep the window open, so the last frame stays visible
- Passes the [Timendus test suite](https://github.com/Timendus/chip8-test-suite)
  (corax+, flags, quirks, keypad and beep)

## Download

Windows builds are on the
[Releases page](https://github.com/turbopizza3000/chiprs/releases). Unzip the
archive, keep the `assets/` folder next to `chiprs.exe`, and run it from a
terminal with the path to a ROM:

```
chiprs.exe path\to\game.ch8
```

On other platforms, build from source (below).

## Build and run

You need a recent stable [Rust toolchain](https://rustup.rs).

```
cargo run --release -- path/to/game.ch8
```

On Linux you also need the ALSA and X11 development libraries, for example on
Debian or Ubuntu:

```
sudo apt-get install libasound2-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev
```

The window icon is loaded from `assets/icon.ico` next to the executable. When
running with `cargo run`, the default icon is shown unless you copy `assets/`
next to the binary in `target/`.

## Usage

```
chiprs <ROM> [--preset <vip|modern>] [--ips <N>] [--paused]
```

| Flag | Default | Description |
|------|---------|-------------|
| `--preset` | `vip` | Quirk preset (see below) |
| `--ips` | `600` | CPU speed in instructions per second (1 to 100000) |
| `-p`, `--paused` | `false` | Start the emulator paused |

Examples:

```
cargo run --release -- rom/game.ch8
cargo run --release -- rom/game.ch8 --preset modern --ips 900
cargo run --release -- rom/game.ch8 --paused
cargo run --release -- --help
```

If a game runs too fast or too slow, adjust `--ips`. If it misbehaves,
try the other preset.

## Controls

The CHIP-8 hex keypad is mapped to the left side of the keyboard:

```
Keyboard        CHIP-8 keypad
1 2 3 4         1 2 3 C
Q W E R   ->    4 5 6 D
A S D F         7 8 9 E
Z X C V         A 0 B F
```

Press `P` to pause or resume. Press `F1` to reset the emulator. Press `Esc` to quit.

## Quirk presets

Different CHIP-8 platforms disagree on a handful of instructions. Most modern
ROMs expect the `modern` preset, and older ones written for the COSMAC VIP
may need `vip`.

| Quirk | `vip` | `modern` |
|-------|:-----:|:--------:|
| `8XY1`/`8XY2`/`8XY3` reset `VF` to 0 | on | off |
| `FX55`/`FX65` increment `I` | on | off |
| Display wait (one sprite per frame) | on | off |
| Sprites clip at the screen edge | on | on |
| `8XY6`/`8XYE` shift `Vx` in place | off | on |
| `BNNN` jumps using `Vx` instead of `V0` | off | on |

## Testing

Unit tests cover the arithmetic flags, memory opcodes, drawing, the stack and
the key wait. Headless ROM tests also verify the IBM logo, corax+ and flags
test ROMs against checked-in display snapshots:

```
cargo test
```

To regenerate the ROM snapshots after an intentional emulator change:

```
$env:UPDATE_SNAPSHOTS=1
cargo test rom_tests
Remove-Item Env:UPDATE_SNAPSHOTS
```

The [Timendus test ROMs](https://github.com/Timendus/chip8-test-suite) report
their results on screen, so they are run by hand:

```
cargo run --release -- rom/corax+.ch8
cargo run --release -- rom/flags.ch8
cargo run --release -- rom/quirks.ch8
cargo run --release -- rom/keypad.ch8
cargo run --release -- rom/beep.ch8
```

## Project layout

```
build.rs           embeds the application icon (Windows)
assets/
  icon.ico         application and window icon
src/
  main.rs          command-line handling and the main loop
  cli.rs           command-line arguments
  graphics.rs      window, rendering and keyboard input
  audio.rs         beep playback
  chip8.rs         the emulator core
  chip8/
    ops.rs         opcode handlers
    quirks.rs      quirk presets
    error.rs       error type
    font.rs        built-in hex font
    tests.rs       unit tests
    rom_tests.rs   headless ROM snapshot tests
tests/
  snapshots/
    ibm_logo.txt
    corax_plus.txt
    flags.txt
```

The core in `chip8/` has no window or audio code. A frontend reads `screen`,
writes `keys`, and calls `step` and `tick_timers` (60 Hz).

## Credits

Demo GIFs show these games, which are not included in this repo. Author
credits come from [this ROM list](https://hackaday.io/project/164830/log/165344):

- Pong by Paul Vervalin
- Breakout by Carmelo Cortez
- Space Invaders by David Winter

Test ROMs from [Timendus/chip8-test-suite](https://github.com/Timendus/chip8-test-suite) (GPL-3.0).

## License

MIT. See [LICENSE](LICENSE).
