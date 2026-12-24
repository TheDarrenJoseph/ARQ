use std::fs;
use std::fs::{File, ReadDir};
use std::io::{BufReader, Error, ErrorKind};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use log::{error, info};
use rand::seq::IteratorRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;
use rodio::{Decoder, DeviceSinkBuilder, Player};
use tokio::task;

use crate::sound::audio_sink::AudioSink;

pub const RESOURCE_MUSIC_BACKGROUND_FOLDER: &str = "resources/background";

pub struct SoundSinks {
    bg_sink: AudioSink
}

pub fn build_sound_sinks() -> SoundSinks {
    let bg_sink = AudioSink::new();
    let mut sinks = SoundSinks { bg_sink };
    sinks.setup_background_music();
    return sinks;
}

pub fn pick_background_track(paths: &mut ReadDir, rng: &mut impl Rng) -> Result<std::io::BufReader<std::fs::File>, std::io::Error> {
    let chosen_dir = paths.choose(rng);
    if let Some(dir_entry) = chosen_dir {
        match dir_entry {
            Ok(de) => {
                let file_path = de.path();
                info!("Picked a new background track: {:?}", file_path);
                let path = de.path();
                Ok(BufReader::new(File::open(path).unwrap()))
            },
            Err(e) => {
                Err(e)
            }
        }
    } else {
        Err(Error::new(ErrorKind::Other, "Unable to choose a file path (ran out of directory paths?)"))
    }
}

pub async fn handle_background_music(sink_arc: Arc<RwLock<Player>>) {
    // Check the music state every 60s 
    let tick_rate = Duration::from_secs_f64(60f64);
    let mut interval = tokio::time::interval(tick_rate);
    
    loop {
        if sink_arc.write().unwrap().empty() {
            let mut paths = fs::read_dir(RESOURCE_MUSIC_BACKGROUND_FOLDER).unwrap();
            let mut rng = rand::make_rng::<Pcg64>();
            match pick_background_track(&mut paths, &mut rng) {
                Ok(track) => {
                    let decoder = Decoder::new_mp3(track).unwrap();
                    sink_arc.write().unwrap().append(decoder);
                },
                Err(e) => {
                    error!("Failed to pick background track: {}", e)
                }
            }
        } else {
            info!("Background audio sink is not empty. Waiting 60s..");
            interval.tick().await;
        }
    }
}


impl SoundSinks {

    pub fn setup_background_music(&mut self) {
        log::info!("Starting background music..");
        let device_sink = DeviceSinkBuilder::open_default_sink().unwrap();

        let player = Player::connect_new(device_sink.mixer());
        let device_sink_arc = Arc::new(device_sink);
        self.bg_sink.set_device_sink(Some(device_sink_arc));
        let player_arc = Arc::new(RwLock::new(player));
        self.bg_sink.set_player(Some(player_arc.clone()));
        
        task::spawn(async {
            handle_background_music(player_arc).await
        });
    }
    pub fn get_bg_sink_mut(&mut self) -> &mut AudioSink {
        &mut self.bg_sink
    }
}

