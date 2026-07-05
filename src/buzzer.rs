use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

pub struct Buzzer {
    stream: cpal::Stream,
    is_playing: Arc<Mutex<bool>>,
}

impl Buzzer {
    pub fn new() -> Self {
        let host = cpal::default_host();
        let device = host.default_output_device().expect("找不到音频输出设备");
        let config = device.default_output_config().unwrap().config();

        let sample_rate = config.sample_rate.0 as f32;
        let mut sample_clock = 0.0f32;
        
        let target_freq = 440.0f32; 

        let is_playing = Arc::new(Mutex::new(false));
        let is_playing_clone = is_playing.clone();

        let stream = device.build_output_stream(
            &config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let playing = *is_playing_clone.lock().unwrap();
                
                for sample in data.iter_mut() {
                    if playing {
                        *sample = (sample_clock * target_freq * 2.0 * std::f32::consts::PI / sample_rate).sin();
                        *sample *= 0.2; 
                        
                        sample_clock = (sample_clock + 1.0) % sample_rate;
                    } else {
                        *sample = 0.0;
                        sample_clock = 0.0;
                    }
                }
            },
            move |err| eprintln!("音频流出错: {}", err),
            None
        ).unwrap();

        stream.play().unwrap();

        Self { stream, is_playing }
    }

    pub fn set_playing(&self, play: bool) {
        if let Ok(mut playing) = self.is_playing.lock() {
            *playing = play;
        }
    }
}
