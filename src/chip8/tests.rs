use super::*;

fn quirks() -> Quirks {
    Quirks {
        vf_reset: true,
        increment_i: true,
        display_wait: false, // off so DXYN doesn't wait for vblank
        clipping: true,
        shifting: false,
        jumping: false,
    }
}

fn chip() -> Chip8 {
    Chip8::new(quirks())
}

fn load(c: &mut Chip8, program: &[u16]) {
    let bytes: Vec<u8> = program.iter().flat_map(|op| op.to_be_bytes()).collect();
    c.load_rom(&bytes).unwrap();
}

/// Loads the program and executes exactly `steps` instructions.
fn run_steps(c: &mut Chip8, program: &[u16], steps: usize) {
    load(c, program);
    for _ in 0..steps {
        c.step().unwrap();
    }
}

/// Executes one instruction per program word (no jumps or skips).
fn run(c: &mut Chip8, program: &[u16]) {
    run_steps(c, program, program.len());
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

#[test]
fn fx55_out_of_bounds_writes_nothing() {
    let mut c = chip();
    c.i = 4095;
    c.v[0] = 0xAA;
    c.v[1] = 0xBB;
    c.load_rom(&0xF155u16.to_be_bytes()).unwrap(); //store V0..=V1 at I

    assert!(matches!(
        c.step(),
        Err(EmuError::OutOfBounds { addr: 4096 })
    ));
    assert_eq!(c.ram[4095], 0);
    assert_eq!(c.i, 4095);
}

#[test]
fn call_depth_overflow_errors() {
    let mut c = chip();
    c.load_rom(&0x2200u16.to_be_bytes()).unwrap(); //CALL 0x200: calls itself forever

    for _ in 0..STACK_SIZE {
        c.step().unwrap();
    }
    assert!(matches!(c.step(), Err(EmuError::StackOverflow)));
}

#[test]
fn fx0a_waits_for_press_and_release() {
    let mut c = chip();
    c.load_rom(&0xF30Au16.to_be_bytes()).unwrap(); //V3 = wait for key

    //no key down: instruction repeats
    c.step().unwrap();
    assert_eq!(c.pc, 0x200);
    assert_eq!(c.v[3], 0);

    //key pressed: still waiting for release
    c.keys[5] = true;
    c.step().unwrap();
    assert_eq!(c.pc, 0x200);
    assert_eq!(c.v[3], 0);

    c.step().unwrap();
    assert_eq!(c.pc, 0x200);
    assert_eq!(c.v[3], 0);

    //key released: instruction completes
    c.keys[5] = false;
    c.step().unwrap();
    assert_eq!(c.v[3], 5);
    assert_eq!(c.pc, 0x202);
}

#[test]
fn skip_ops_reject_nonzero_n() {
    let mut c = chip();
    c.load_rom(&0x5121u16.to_be_bytes()).unwrap(); //5XY1 is not a valid opcode
    assert!(matches!(
        c.step(),
        Err(EmuError::UnknownOpcode { raw: 0x5121, .. })
    ));

    let mut c = chip();
    c.load_rom(&0x9121u16.to_be_bytes()).unwrap(); //9XY1
    assert!(matches!(
        c.step(),
        Err(EmuError::UnknownOpcode { raw: 0x9121, .. })
    ));
}

#[test]
fn shift_right_copies_vy_by_default() {
    let mut c = chip(); // shifting: false (VIP)
    run(&mut c, &[0x60FF, 0x6105, 0x8016]); // V0=255, V1=5, V0 = V1 >> 1
    assert_eq!(c.v[0], 2);
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn shift_right_in_place_with_shifting_quirk() {
    let mut c = Chip8::new(Quirks {
        shifting: true,
        ..quirks()
    });
    run(&mut c, &[0x6005, 0x61FF, 0x8016]); // V0=5, V1=255; Vy must be ignored
    assert_eq!(c.v[0], 2); // would be 0x7F if Vy were used
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn shift_left_sets_vf_to_the_bit_shifted_out() {
    let mut c = chip();
    run(&mut c, &[0x6181, 0x801E]); // V1=0x81, V0 = V1 << 1
    assert_eq!(c.v[0], 0x02);
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn logic_ops_reset_vf_when_quirk_on() {
    let mut c = chip();
    run(&mut c, &[0x6F01, 0x600F, 0x61F0, 0x8011]); // VF=1, V0 |= V1
    assert_eq!(c.v[0], 0xFF);
    assert_eq!(c.v[0xF], 0);
}

#[test]
fn logic_ops_keep_vf_when_quirk_off() {
    let mut c = Chip8::new(Quirks {
        vf_reset: false,
        ..quirks()
    });
    run(&mut c, &[0x6F01, 0x600F, 0x61F0, 0x8011]);
    assert_eq!(c.v[0xF], 1);
}

#[test]
fn reset_restores_initial_state_and_reloads_rom() {
    let mut c = chip();
    c.load_rom(&0x600Au16.to_be_bytes()).unwrap();
    c.step().unwrap();

    // Dirty RAM: overwrite a ROM byte, and write one outside the ROM and font.
    c.ram[0x200] = 0xFF;
    c.ram[0x300] = 0xAA;
    // Dirty the font too, so reset has to reload it.
    c.ram[FONT_START] = 0x00;

    c.i = 0x300;
    c.screen[0] = true;
    c.delay_timer = 12;
    c.sound_timer = 7;
    c.keys[5] = true;
    c.wait_key = Some(5);
    c.stack[0] = 0x222;
    c.sp = 1;
    c.draw_flag = false;
    c.vblank = true;

    c.reset();

    assert_eq!(c.pc, 0x200);
    assert_eq!(c.i, 0);
    assert_eq!(c.v, [0; NUM_REG]);
    assert_eq!(c.screen, [false; SCREEN_HEIGHT * SCREEN_WIDTH]);
    assert_eq!(c.delay_timer, 0);
    assert_eq!(c.sound_timer, 0);
    assert_eq!(c.keys, [false; NUM_KEYS]);
    assert_eq!(c.stack, [0; STACK_SIZE]);
    assert_eq!(c.sp, 0);
    assert!(c.draw_flag);
    assert!(!c.vblank);
    assert!(c.wait_key.is_none());

    // ROM restored (the overwritten byte is back).
    assert_eq!(&c.ram[0x200..0x202], &0x600Au16.to_be_bytes());
    // Memory outside the ROM and font is cleared.
    assert_eq!(c.ram[0x300], 0);
    // Font reloaded.
    assert_eq!(&c.ram[FONT_START..FONT_START + FONT.len()], &FONT);
}

#[test]
fn store_registers_increments_i_only_with_quirk() {
    let mut c = chip();
    c.i = 0x300;
    run(&mut c, &[0xF255]); // store V0..=V2
    assert_eq!(c.i, 0x303); // x + 1 added (VIP)

    let mut c = Chip8::new(Quirks {
        increment_i: false,
        ..quirks()
    });
    c.i = 0x300;
    run(&mut c, &[0xF255]);
    assert_eq!(c.i, 0x300);
}

#[test]
fn bnnn_jumps_with_v0_by_default() {
    let mut c = chip();
    run(&mut c, &[0x6010, 0xB300]); // V0 = 0x10, jump to 0x300 + V0
    assert_eq!(c.pc, 0x310);
}

#[test]
fn bnnn_jumps_with_vx_under_jumping_quirk() {
    let mut c = Chip8::new(Quirks {
        jumping: true,
        ..quirks()
    });
    run(&mut c, &[0x6320, 0xB300]); // V3 = 0x20, x = 3, V0 stays 0
    assert_eq!(c.pc, 0x320);
}

#[test]
fn display_wait_blocks_draw_until_tick() {
    let mut c = Chip8::new(Quirks {
        display_wait: true,
        ..quirks()
    });
    c.i = 0x300;
    c.ram[0x300] = 0x80;
    load(&mut c, &[0xD011]);

    c.step().unwrap();
    assert!(!c.screen[0]); // nothing drawn yet
    assert_eq!(c.pc, 0x200); // the instruction will run again

    c.tick_timers(); // vblank
    c.step().unwrap();
    assert!(c.screen[0]);
    assert_eq!(c.pc, 0x202);
}

#[test]
fn sprite_clips_at_right_edge_when_clipping_on() {
    let mut c = chip();
    c.ram[0x300] = 0xFF;
    run(&mut c, &[0x603E, 0x6100, 0xA300, 0xD011]); // x = 62, y = 0
    assert!(c.screen[62] && c.screen[63]);
    assert!(!c.screen[0] && !c.screen[1]); // nothing wrapped
}

#[test]
fn sprite_wraps_at_right_edge_when_clipping_off() {
    let mut c = Chip8::new(Quirks {
        clipping: false,
        ..quirks()
    });
    c.ram[0x300] = 0xFF;
    run(&mut c, &[0x603E, 0x6100, 0xA300, 0xD011]);
    assert!(c.screen[62] && c.screen[63]);
    assert!(c.screen[0] && c.screen[1]); // wrapped to the left edge
}

#[test]
fn skip_if_equal_skips_the_next_instruction() {
    let mut c = chip();
    // V0=5; skip next if V0 == 5 (V1 stays 0); V2=1. Three instructions run.
    run_steps(&mut c, &[0x6005, 0x3005, 0x6101, 0x6201], 3);
    assert_eq!(c.v[1], 0);
    assert_eq!(c.v[2], 1);
}

#[test]
fn skip_if_equal_does_nothing_when_not_equal() {
    let mut c = chip();
    run_steps(&mut c, &[0x6005, 0x3006, 0x6101], 3);
    assert_eq!(c.v[1], 1);
}

#[test]
fn call_and_return_restore_the_program_counter() {
    let mut c = chip();
    // 0x200: call 0x204 | 0x202: jump 0x208 | 0x204: V0=7 | 0x206: return | 0x208: V1=1
    run_steps(&mut c, &[0x2204, 0x1208, 0x6007, 0x00EE, 0x6101], 5);
    assert_eq!(c.v[0], 7);
    assert_eq!(c.v[1], 1);
    assert_eq!(c.pc, 0x20A);
    assert_eq!(c.sp, 0);
}

#[test]
fn reverse_sub_sets_not_borrow_flag() {
    let mut c = chip();
    run(&mut c, &[0x6003, 0x6105, 0x8017]); // V0 = V1 - V0 = 2, no borrow
    assert_eq!(c.v[0], 2);
    assert_eq!(c.v[0xF], 1);

    let mut c = chip();
    run(&mut c, &[0x6005, 0x6103, 0x8017]); // 3 - 5 borrows
    assert_eq!(c.v[0], 254);
    assert_eq!(c.v[0xF], 0);
}

#[test]
fn bcd_edge_values() {
    for (value, digits) in [
        (0u8, [0, 0, 0]),
        (7, [0, 0, 7]),
        (100, [1, 0, 0]),
        (255, [2, 5, 5]),
    ] {
        let mut c = chip();
        c.i = 0x300;
        c.v[0] = value;
        run(&mut c, &[0xF033]);
        assert_eq!(&c.ram[0x300..0x303], &digits);
    }
}

#[test]
fn add_to_i_wraps_instead_of_overflowing() {
    let mut c = chip();
    c.i = 0xFFFF;
    run(&mut c, &[0x6001, 0xF01E]); // V0 = 1, I += V0
    assert_eq!(c.i, 0);
}

#[test]
fn font_glyph_address_for_a_digit() {
    let mut c = chip();
    run(&mut c, &[0x600A, 0xF029]); // V0 = 0xA, I = glyph for A
    assert_eq!(c.i as usize, FONT_START + 0xA * FONT_SIZE);
}

#[test]
fn key_skip_instructions() {
    let mut c = chip();
    c.keys[5] = true;
    // V0=5; skip if key V0 pressed (skips V1=1); V2=1
    run_steps(&mut c, &[0x6005, 0xE09E, 0x6101, 0x6201], 3);
    assert_eq!(c.v[1], 0);
    assert_eq!(c.v[2], 1);

    let mut c = chip(); // key 5 not pressed
    // V0=5; skip if key V0 NOT pressed (skips V1=1); V2=1
    run_steps(&mut c, &[0x6005, 0xE0A1, 0x6101, 0x6201], 3);
    assert_eq!(c.v[1], 0);
    assert_eq!(c.v[2], 1);
}

#[test]
fn timers_count_down_once_per_tick() {
    let mut c = chip();
    run(&mut c, &[0x6005, 0xF015]); // delay timer = 5
    c.tick_timers();
    load(&mut c, &[0xF107]); // V1 = delay timer
    c.step().unwrap();
    assert_eq!(c.v[1], 4);
}

#[test]
fn unknown_opcode_reports_raw_value_and_address() {
    let mut c = chip();
    load(&mut c, &[0x8009]);
    assert!(matches!(
        c.step(),
        Err(EmuError::UnknownOpcode {
            raw: 0x8009,
            pc: 0x200
        })
    ));
}

#[test]
fn fetch_past_end_of_ram_is_an_error() {
    let mut c = chip();
    c.pc = 0xFFF; // the second byte of the instruction would be at 0x1000
    assert!(matches!(
        c.step(),
        Err(EmuError::OutOfBounds { addr: 0x1000 })
    ));
}

#[test]
fn load_rom_rejects_oversized_roms() {
    let mut c = chip();
    assert!(c.load_rom(&vec![0; 4096 - 0x200]).is_ok());
    assert!(c.load_rom(&vec![0; 4096 - 0x200 + 1]).is_err());
}
