use super::*;

fn chip() -> Chip8 {
    Chip8::new(Quirks {
        vf_reset: true,
        increment_i: true,
        display_wait: false,
        clipping: true,
        shifting: false,
        jumping: false,
    })
}

fn run(c: &mut Chip8, program: &[u16]) {
    let bytes: Vec<u8> = program.iter().flat_map(|op| op.to_be_bytes()).collect();
    c.load_rom(&bytes).unwrap();
    for _ in 0..program.len() {
        c.step().unwrap();
    }
}
