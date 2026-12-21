use rodio::{MixerDeviceSink, Player};

pub struct Audio {
    handle: MixerDeviceSink,
    player: Player,
}
