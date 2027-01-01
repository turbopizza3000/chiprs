//! Runs the Timendus test ROMs without a window and compares the final screen
//! with a checked-in snapshot. Regenerate snapshots with `UPDATE_SNAPSHOTS=1`.
#![allow(dead_code)]

use super::*;
use std::path::PathBuf;

/// About 700 instructions per second at 60 frames per second.
const STEPS_PER_FRAME: usize = 12;
/// Emulated time, so this runs in milliseconds, not 20 real seconds.
const FRAMES: u32 = 1200;

/// (frame, key, pressed): set a key at the start of a frame.
type Input = (u32, usize, bool);

fn project_path(parts: &[&str]) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.extend(parts);
    path
}

/// The screen as text: 32 lines of 64 characters, `#` for on and `.` for off.
fn screen_text(c: &Chip8) -> String {
    let mut out = String::new();
    for row in c.screen.chunks(SCREEN_WIDTH) {
        out.extend(row.iter().map(|&on| if on { '#' } else { '.' }));
        out.push('\n');
    }
    out
}

fn run_rom(name: &str, quirks: Quirks, inputs: &[Input]) -> String {
    let rom = std::fs::read(project_path(&["rom", name]))
        .unwrap_or_else(|e| panic!("cannot read rom/{name}: {e}"));

    let mut c = Chip8::new(quirks);
    c.load_rom(&rom).unwrap();

    for frame in 0..FRAMES {
        for &(f, key, pressed) in inputs {
            if f == frame {
                c.keys[key] = pressed;
            }
        }
        for _ in 0..STEPS_PER_FRAME {
            c.step().expect("emulation error");
        }
        c.tick_timers();
    }

    screen_text(&c)
}

fn check_snapshot(name: &str, actual: &str) {
    let path = project_path(&["tests", "snapshots", &format!("{name}.txt")]);

    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }

    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "missing snapshot {}; run with UPDATE_SNAPSHOTS=1",
            path.display()
        )
    });
    // Normalize line endings in case git converted them on Windows.
    assert_eq!(
        actual,
        expected.replace("\r\n", "\n"),
        "screen differs from {}",
        path.display()
    );
}

fn no_wait() -> Quirks {
    Quirks {
        display_wait: false,
        ..Quirks::vip()
    }
}

#[test]
fn ibm_logo() {
    check_snapshot("ibm_logo", &run_rom("ibm_logo.ch8", Quirks::vip(), &[]));
}

#[test]
fn corax_plus() {
    check_snapshot("corax_plus", &run_rom("corax+.ch8", no_wait(), &[]));
}

#[test]
fn flags() {
    check_snapshot("flags", &run_rom("flags.ch8", no_wait(), &[]));
}
