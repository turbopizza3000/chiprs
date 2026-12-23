use crate::audio::Audio;
use crate::chip8::{Chip8, Quirks};
use crate::graphics::Display;

mod audio;
mod chip8;
mod graphics;

fn main() {
    let quirks = Quirks {
        vf_reset: true,
        increment_i: true,
        display_wait: true,
        clipping: true,
        shifting: false,
        jumping: false,
    };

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

        if !halted {
            for _ in 0..10 {
                if let Err(e) = chip.step() {
                    eprintln!("emulator error: {e}");
                    halted = true;
                    break;
                }
            }
        }

        if let Some(a) = &audio {
            a.set_beeping(chip.sound_timer > 0);
        }

        chip.tick_timers();

        if chip.draw_flag {
            display.render(&chip.screen);
            chip.draw_flag = false;
        }

        display.present();
    }
}
