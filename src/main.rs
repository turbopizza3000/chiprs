//! CHIP-8 emulator frontend: window, input, sound and the main loop.
use clap::Parser;

use crate::audio::Audio;
use crate::chip8::Chip8;
use crate::cli::Cli;
use crate::graphics::Display;

mod audio;
mod chip8;
mod cli;
mod graphics;

fn main() {
    let cli = Cli::parse();

    let quirks = cli.quirks();
    let path = &cli.rom;
    let steps_per_frame = cli.steps_per_frame();

    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("failed to read {}: {e}", path.display());
            return;
        }
    };

    let mut chip = Chip8::new(quirks);
    if let Err(e) = chip.load_rom(&bytes) {
        eprintln!("failed to load ROM: {e}");
        return;
    }

    let mut display = Display::new().expect("failed to create window");
    let audio = Audio::new();
    let mut halted = false;

    while display.is_open() {
        display.update_keys(&mut chip.keys);

        // On an error, halt the CPU but keep the window open.
        if !halted {
            for _ in 0..steps_per_frame {
                if let Err(e) = chip.step() {
                    eprintln!("emulator error: {e}");
                    halted = true;
                    break;
                }
            }
        }

        // Beep while the sound timer is running. Checked before the tick so a timer of 1 still sounds for a frame.
        if let Some(a) = &audio {
            a.set_beeping(chip.sound_timer > 0);
        }

        // Timers tick once per frame (60 Hz).
        chip.tick_timers();

        // Rebuild the buffer only when the screen changed
        if chip.draw_flag {
            display.render(&chip.screen);
            chip.draw_flag = false;
        }

        // Present every frame so the window stays responsive.
        display.present();
    }
}
