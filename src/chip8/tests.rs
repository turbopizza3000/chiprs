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

#[test]
fn add_sets_carry() {
    let mut c = chip();
    run(&mut c, &[0x60FF, 0x6102, 0x8014]); //V0=255, V1=2, V0+=V1
    assert_eq!(c.v[0], 1);
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn sub_sets_not_borrow_flag() {
    let mut c = chip();
    run(&mut c, &[0x6005, 0x6103, 0x8015]); //V0=5, V1=3, V0-=V1
    assert_eq!(c.v[0], 2);
    assert_eq!(c.v[0xF], 1);

    let mut c = chip();
    run(&mut c, &[0x6003, 0x6105, 0x8015]); //V0=3, V1=5, V0-=V1
    assert_eq!(c.v[0], 254); //3 - 5 borrows
    assert_eq!(c.v[0xF], 0);
}

#[test]
fn flag_wins_when_x_is_vf() {
    let mut c = chip();
    run(&mut c, &[0x6FFF, 0x6101, 0x8F14]); // VF=255, V1=1, VF+=V1
    assert_eq!(c.v[0xF], 1); // carry flag, not the sum; wrapped sum is 0
}

#[test]
fn bcd_splits_digits() {
    let mut c = chip();
    c.i = 0x300;
    run(&mut c, &[0x609C, 0xF033]); //V0=156, FX33
    assert_eq!(&c.ram[0x300..0x303], &[1, 5, 6]);
}

#[test]
fn store_load_roundtrip() {
    let mut c = chip();
    c.i = 0x300;
    //V0=1, V1=2, V2=3, FX55 with x=2, clear V0..V2, FX65 with x=2
    run(&mut c, &[0x6001, 0x6102, 0x6203, 0xF255]);
    c.v[0] = 0;
    c.v[1] = 0;
    c.v[2] = 0;
    c.i = 0x300; //increment_i moved it
    c.pc = 0x200;
    c.load_rom(&0xF265u16.to_be_bytes()).unwrap();
    c.step().unwrap();
    assert_eq!(&c.v[0..3], &[1, 2, 3]);
}

#[test]
fn draw_collision_sets_vf() {
    let mut c = chip();
    c.i = 0x300;
    c.ram[0x300] = 0b1000_0000;
    //V0=0, V1=0, draw 1 row twice
    run(&mut c, &[0x6000, 0x6100, 0xD011, 0xD011]);
    assert!(!c.screen[0]); //erased by the second draw
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn ret_with_empty_stack_errors() {
    let mut c = chip();
    c.load_rom(&0x00EEu16.to_be_bytes()).unwrap();
    assert!(matches!(c.step(), Err(EmuError::StackUnderflow)));
}
