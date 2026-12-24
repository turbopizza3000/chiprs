pub struct Quirks {
    pub vf_reset: bool,
    pub increment_i: bool,
    pub display_wait: bool,
    pub clipping: bool,
    pub shifting: bool,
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
