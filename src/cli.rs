use crate::chip8::Quirks;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Highest accepted `--ips`. At 60 frames per second this is about 1,666
/// instructions per frame, so input and window events are still handled promptly.
pub const MAX_IPS: u32 = 100_000;

#[derive(ValueEnum, Clone)]
enum Preset {
    Vip,
    Modern,
}

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    /// Path to the ROM file
    pub rom: PathBuf,
    /// Quirks preset
    #[arg(long, value_enum, default_value_t = Preset::Vip)]
    preset: Preset,
    /// CPU speed in instructions per second
    #[arg(
        long,
        default_value_t = 600,
        value_parser = clap::value_parser!(u32).range(1..=i64::from(MAX_IPS))
    )]
    ips: u32,
    /// Starts the emulator paused
    #[arg(short, long)]
    paused: bool,
}

impl Cli {
    pub fn quirks(&self) -> Quirks {
        match self.preset {
            Preset::Modern => Quirks::modern(),
            Preset::Vip => Quirks::vip(),
        }
    }

    pub fn ips(&self) -> u32 {
        self.ips
    }

    pub fn paused(&self) -> bool {
        self.paused
    }
}
