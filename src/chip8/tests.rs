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
    run(&mut c, &[0x6FFF, 0x6102, 0x8F14]); // VF=255, V1=2, VF+=V1
    assert_eq!(c.v[0xF], 1); // carry flag, not the sum
}
