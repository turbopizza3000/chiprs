//! CHIP-8 emulator frontend: window, input, sound and the main loop.
use crate::audio::Audio;
use crate::chip8::{Chip8, Quirks};
use crate::graphics::Display;

mod audio;
mod chip8;
mod cli;
mod graphics;

fn main() {
    let quirks = Quirks::vip();

    let mut chip = Chip8::new(quirks);
    let mut display = Display::new().unwrap();
    let audio = Audio::new();

    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "rom/ibm_logo.ch8".to_string());

    let bytes = std::fs::read(&path).expect("failed to read ROM");
    chip.load_rom(&bytes).expect("failed to load ROM");

    let mut halted = false;

    while display.is_open() {
        display.update_keys(&mut chip.keys);

        // Run roughly 600 instructions per second (10 per 60 Hz frame).
        // On an error, halt the CPU but keep the window open.
        if !halted {
            for _ in 0..10 {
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
