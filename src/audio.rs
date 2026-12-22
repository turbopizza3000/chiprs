use rodio::source::SineWave;
use rodio::{MixerDeviceSink, Player, Source};

pub struct Audio {
    _handle: MixerDeviceSink,
    player: Player,
}

impl Audio {
    pub fn new() -> Option<Self> {
        let handle = rodio::DeviceSinkBuilder::open_default_sink().ok()?;
        let player = Player::connect_new(&handle.mixer());

        let source = SineWave::new(432.0).amplify(0.1);

        player.pause();
        player.append(source);

        Some(Self {
            _handle: handle,
            player,
        })
    }

    pub fn set_beeping(&self, on: bool) {
        if on {
            self.player.play();
        } else {
            self.player.pause();
        }
    }
}
