//! Beep playback (rodio). A tone plays while the sound timer is above zero.
use rodio::source::SineWave;
use rodio::{MixerDeviceSink, Player, Source};

/// A paused sine tone that is played or paused on demand.
pub struct Audio {
    /// Kept only so the output device stays open; dropping it stops the sound.
    _handle: MixerDeviceSink,
    player: Player,
}

impl Audio {
    /// Returns `None` when no audio device is available, so the emulator can run silently.
    pub fn new() -> Option<Self> {
        let handle = rodio::DeviceSinkBuilder::open_default_sink().ok()?;
        let player = Player::connect_new(handle.mixer());

        let source = SineWave::new(432.0).amplify(0.1);

        player.pause();
        player.append(source);

        Some(Self {
            _handle: handle,
            player,
        })
    }

    /// Plays the tone while `on` is true, pauses it otherwise.
    pub fn set_beeping(&self, on: bool) {
        if on {
            self.player.play();
        } else {
            self.player.pause();
        }
    }
}
