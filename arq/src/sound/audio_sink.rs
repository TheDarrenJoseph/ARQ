use std::sync::{Arc, RwLock};

use rodio::{MixerDeviceSink, Player};

pub struct AudioSink {
    device_sink: Option<Arc<MixerDeviceSink>>,
    player: Option<Arc<RwLock<Player>>>,
}

impl AudioSink {
    pub fn new() -> AudioSink {
        AudioSink {
            device_sink: None,
            player: None,
        }
    }
    pub fn set_device_sink(&mut self, os: Option<Arc<MixerDeviceSink>>) {
        self.device_sink = os;
    }
    pub fn get_player(&self) -> &Option<Arc<RwLock<Player>>> {
        &self.player
    }
    pub fn set_player(&mut self, sink: Option<Arc<RwLock<Player>>>) {
        self.player = sink;
    }

    pub fn pause(&mut self) {
        if let Some(sink) = &self.get_player() {
            let writeable = sink.write();
            if let Ok(w) = writeable {
                w.pause();
            } else {
                log::error!("No write lock.");
            }
        } else {
            log::error!("No bg sink to manage.");
        }
    }

    pub fn play(&mut self) {
        if let Some(sink) = &self.get_player() {
            let writeable = sink.write();
            if let Ok(w) = writeable {
                w.play();
            } else {
                log::error!("No write lock.");
            }
        } else {
            log::error!("No bg sink to manage.");
        }
    }

    pub fn configure(&mut self, volume: u32) {
        if let Some(sink) = &self.get_player() {
            let writeable = sink.write();
            if let Ok(w) = writeable {
                log::info!("Handling background music...");
                let float_volume = (volume as f32 / 100.0) as f32;
                w.set_volume(float_volume);
            } else {
                log::error!("No write lock.");
            }
        } else {
            log::error!("No bg sink to manage.");
        }
    }
}
