use crate::chip8::{Chip8, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::graphics::Display;

mod chip8;
mod graphics;

fn main() {
    let mut chip = Chip8::new();
    let mut display = Display::new().unwrap();

    let bytes = std::fs::read("rom/ibm_logo.ch8");
    let rom = chip.load_rom(&bytes.unwrap());

    while display.is_open() {
        display.update_keys(&mut chip.keys);

        for _ in 0..10 {
            chip.step();
        }

        chip.tick_timers();
        if chip.draw_flag {
            display.render(&chip.screen);
            chip.draw_flag = false;
        }

        display.present();
    }
}
