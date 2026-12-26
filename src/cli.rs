use crate::chip8::Quirks;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(ValueEnum, Clone)]
enum Preset {
    Vip,
    Modern,
}

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    /// Path to the ROM file
    pub rom: PathBuf,
    /// Quirks preset
    #[arg(long, value_enum, default_value_t = Preset::Vip)]
    preset: Preset,
    /// CPU speed in instructions per second
    #[arg(long, default_value_t = 600)]
    ips: u32,
}

impl Cli {
    pub fn quirks(&self) -> Quirks {
        match self.preset {
            Preset::Modern => Quirks::modern(),
            Preset::Vip => Quirks::vip(),
        }
    }

    pub fn steps_per_frame(&self) -> u32 {
        (self.ips / 60).max(1)
    }

    pub fn ips(&self) -> u32 {
        self.ips
    }
}
