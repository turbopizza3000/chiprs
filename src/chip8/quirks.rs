/// Behavior differences between CHIP-8 platforms. `Quirks::vip()` matches the
/// original COSMAC VIP; `Quirks::modern()` matches CHIP-48/SUPER-CHIP-style ROMs.
pub struct Quirks {
    /// 8XY1/8XY2/8XY3 reset VF to 0 (VIP).
    pub vf_reset: bool,
    /// FX55/FX65 leave I pointing past the last register transferred (VIP).
    pub increment_i: bool,
    /// DXYN waits for the next 60 Hz tick, so at most one sprite is drawn per frame (VIP).
    pub display_wait: bool,
    /// Sprites are cut off at the screen edge instead of wrapping around.
    pub clipping: bool,
    /// 8XY6/8XYE shift Vx in place. When false, Vy is copied into Vx first (VIP).
    pub shifting: bool,
    /// BNNN jumps to NNN + Vx (x = high nibble of NNN). When false, uses V0 (VIP).
    pub jumping: bool,
}

impl Quirks {
    pub fn vip() -> Self {
        Quirks {
            vf_reset: true,
            increment_i: true,
            display_wait: true,
            clipping: true,
            shifting: false,
            jumping: false,
        }
    }
    #[allow(dead_code)]
    pub fn modern() -> Self {
        Quirks {
            vf_reset: false,
            increment_i: false,
            display_wait: false,
            clipping: true,
            shifting: true,
            jumping: true,
        }
    }
}
