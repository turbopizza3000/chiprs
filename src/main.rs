//! CHIP-8 emulator frontend: window, input, sound and the main loop.
use clap::Parser;
use std::process::ExitCode;

use crate::audio::Audio;
use crate::chip8::Chip8;
use crate::cli::Cli;
use crate::graphics::Display;

mod audio;
mod chip8;
mod cli;
mod graphics;

fn main() -> ExitCode {
    /// The main loop runs at this many frames per second (also the timer rate).
    const FPS: u32 = 60;

    let cli = Cli::parse();

    let quirks = cli.quirks();
    let path = &cli.rom;

    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("failed to read {}: {e}", path.display());
            return ExitCode::FAILURE;
        }
    };

    let mut chip = Chip8::new(quirks);
    if let Err(e) = chip.load_rom(&bytes) {
        eprintln!("failed to load ROM: {e}");
        return ExitCode::FAILURE;
    }

    let mut display = Display::new().expect("failed to create window");
    let audio = Audio::new();
    let mut halted = false;
    let mut paused = cli.paused();
    let mut pause_key_held = false;
    let mut reset_key_held = false;

    let ips = cli.ips();
    let mut budget: u32 = 0; // instructions owed, carried between frames

    while display.is_open() {
        let pause_key_down = display.pause_key_held();
        if pause_key_down && !pause_key_held {
            paused = !paused;
        }
        pause_key_held = pause_key_down;

        let reset_key_down = display.reset_key_held();
        if reset_key_down && !reset_key_held {
            chip.reset();
            halted = false;
            budget = 0;

            if let Some(a) = &audio {
                a.set_beeping(false);
            }
        }
        reset_key_held = reset_key_down;

        display.update_keys(&mut chip.keys);

        if !paused {
            // Add this frame's share, run the whole instructions, keep the remainder.
            budget += ips;
            let steps = budget / FPS;
            budget %= FPS;

            // On an error, halt the CPU but keep the window open.
            if !halted {
                for _ in 0..steps {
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
        } else if let Some(a) = &audio {
            a.set_beeping(false);
        }

        // Rebuild the buffer only when the screen changed
        if chip.draw_flag {
            display.render(&chip.screen);
            chip.draw_flag = false;
        }

        // Present every frame so the window stays responsive.
        display.present();
    }

    ExitCode::SUCCESS
}
