use chat_core::{CoreEvent, EventBus, EventType};
use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, OutputStream, Sink};
use std::collections::VecDeque;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tracing::{debug, warn};

#[derive(Debug, Clone)]
enum AudioCommand {
    PlayEventSound {
        event_type: EventType,
        volume: f32,
        custom_path: Option<PathBuf>,
    },
    SpeakTts {
        text: String,
        voice: String,
        rate: f32,
        volume: f32,
        priority: bool,
    },
    SkipTts,
    ClearTts,
}

#[derive(Clone)]
pub struct AudioEngine {
    tx: mpsc::UnboundedSender<AudioCommand>,
    queue_state: Arc<Mutex<VecDeque<TtsItem>>>,
}

#[derive(Debug, Clone)]
struct TtsItem {
    text: String,
    voice: String,
    rate: f32,
    volume: f32,
}

impl AudioEngine {
    pub fn start(bus: EventBus) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel::<AudioCommand>();
        let queue_state = Arc::new(Mutex::new(VecDeque::<TtsItem>::new()));
        let queue_for_audio = queue_state.clone();

        // Spawn dedicated blocking worker for rodio SFX + TTS without stalling tokio tasks
        std::thread::Builder::new()
            .name("pulsechat-audio".to_string())
            .spawn(move || {
                let stream = OutputStream::try_default().ok();
                let stream_handle = stream.as_ref().map(|(_, h)| h.clone());
                let mut tts_engine = tts::Tts::default().ok();
                let mut current_speaking = false;

                while let Some(cmd) = rx.blocking_recv() {
                    match cmd {
                        AudioCommand::PlayEventSound {
                            event_type,
                            volume,
                            custom_path,
                        } => {
                            if let Some(handle) = &stream_handle {
                                if let Ok(sink) = Sink::try_new(handle) {
                                    sink.set_volume(volume.clamp(0.0, 1.0));
                                    let custom_src = custom_path
                                        .as_ref()
                                        .filter(|p| p.is_file())
                                        .and_then(|p| File::open(p).ok())
                                        .and_then(|f| Decoder::new(BufReader::new(f)).ok());
                                    if let Some(src) = custom_src {
                                        sink.append(src);
                                    } else {
                                        sink.append(synthesize_chime(event_type));
                                    }
                                    sink.detach();
                                }
                            }
                        }
                        AudioCommand::SpeakTts {
                            text,
                            voice,
                            rate,
                            volume,
                            priority,
                        } => {
                            let item = TtsItem {
                                text,
                                voice,
                                rate,
                                volume,
                            };
                            {
                                let mut q = queue_for_audio.lock().unwrap();
                                if q.len() < 40 {
                                    if priority {
                                        q.push_front(item);
                                    } else {
                                        q.push_back(item);
                                    }
                                }
                            }
                            if let Some(engine) = tts_engine.as_mut() {
                                drain_tts_queue(engine, &queue_for_audio, &bus, &mut current_speaking);
                            } else {
                                debug!("TTS unavailable on this system; skipping utterance");
                                queue_for_audio.lock().unwrap().clear();
                            }
                        }
                        AudioCommand::SkipTts => {
                            if let Some(engine) = tts_engine.as_mut() {
                                let _ = engine.stop();
                                drain_tts_queue(engine, &queue_for_audio, &bus, &mut current_speaking);
                            }
                        }
                        AudioCommand::ClearTts => {
                            queue_for_audio.lock().unwrap().clear();
                            if let Some(engine) = tts_engine.as_mut() {
                                let _ = engine.stop();
                            }
                            current_speaking = false;
                            bus.publish(CoreEvent::TtsQueueUpdated {
                                pending: 0,
                                speaking: false,
                            });
                        }
                    }
                }
            })
            .unwrap_or_else(|e| {
                warn!("failed to spawn audio worker thread: {}", e);
                std::process::abort();
            });

        Self { tx, queue_state }
    }

    pub fn play_notification(&self, event_type: EventType, volume_pct: u8, custom_path: &str) {
        let custom = if custom_path.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(custom_path.trim()))
        };
        let _ = self.tx.send(AudioCommand::PlayEventSound {
            event_type,
            volume: (volume_pct as f32 / 100.0).clamp(0.0, 1.0),
            custom_path: custom,
        });
    }

    pub fn speak(&self, text: &str, voice: &str, rate: f32, volume_pct: u8, priority: bool) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        // Cap length to avoid long abuse messages blocking TTS
        let safe_text: String = trimmed.chars().take(240).collect();
        let _ = self.tx.send(AudioCommand::SpeakTts {
            text: safe_text,
            voice: voice.to_string(),
            rate: rate.clamp(0.5, 2.0),
            volume: (volume_pct as f32 / 100.0).clamp(0.0, 1.0),
            priority,
        });
    }

    pub fn skip_tts(&self) {
        let _ = self.tx.send(AudioCommand::SkipTts);
    }

    pub fn clear_tts(&self) {
        let _ = self.tx.send(AudioCommand::ClearTts);
    }

    pub fn pending_tts(&self) -> usize {
        self.queue_state.lock().unwrap().len()
    }

    pub fn available_voices() -> Vec<String> {
        let Ok(engine) = tts::Tts::default() else {
            return Vec::new();
        };
        engine
            .voices()
            .unwrap_or_default()
            .into_iter()
            .map(|v| v.name().to_string())
            .collect()
    }
}

fn drain_tts_queue(
    engine: &mut tts::Tts,
    queue: &Arc<Mutex<VecDeque<TtsItem>>>,
    bus: &EventBus,
    speaking: &mut bool,
) {
    while let Some(item) = {
        let mut q = queue.lock().unwrap();
        q.pop_front()
    } {
        *speaking = true;
        let pending = queue.lock().unwrap().len();
        bus.publish(CoreEvent::TtsQueueUpdated {
            pending,
            speaking: true,
        });

        if !item.voice.trim().is_empty() {
            if let Ok(voices) = engine.voices() {
                if let Some(found) = voices.into_iter().find(|v| v.name() == item.voice) {
                    let _ = engine.set_voice(&found);
                }
            }
        }
        let _ = engine.set_rate(item.rate);
        let _ = engine.set_volume(item.volume);
        let _ = engine.speak(&item.text, false);
    }
    *speaking = false;
    bus.publish(CoreEvent::TtsQueueUpdated {
        pending: 0,
        speaking: false,
    });
}

/// Generates a warm, non-harsh harmonic chime buffer per event category.
pub fn synthesize_chime(event_type: EventType) -> SamplesBuffer<f32> {
    let sample_rate = 44_100u32;
    let notes: &[f32] = match event_type {
        EventType::Superchat => &[587.33, 880.0, 1174.66],
        EventType::Gift => &[523.25, 659.25, 783.99],
        EventType::Cheers => &[440.0, 554.37, 659.25],
        EventType::Donation | EventType::Subscription => &[493.88, 739.99],
        EventType::Chat => &[440.0],
    };

    let note_samples = (sample_rate as f32 * 0.11) as usize;
    let total = note_samples * notes.len();
    let mut samples = Vec::with_capacity(total);

    for &freq in notes {
        for i in 0..note_samples {
            let t = i as f32 / sample_rate as f32;
            let env = (1.0 - (i as f32 / note_samples as f32)).powf(1.8)
                * (i as f32 / (sample_rate as f32 * 0.008)).min(1.0);
            let wave = (2.0 * std::f32::consts::PI * freq * t).sin() * 0.22
                + (2.0 * std::f32::consts::PI * (freq * 2.0) * t).sin() * 0.05;
            samples.push(wave * env);
        }
    }

    SamplesBuffer::new(1, sample_rate, samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chime_synthesis_generates_bounded_samples() {
        let buf = synthesize_chime(EventType::Superchat);
        let collected: Vec<f32> = buf.collect();
        assert!(!collected.is_empty());
        assert!(collected.iter().all(|s| s.is_finite() && s.abs() <= 0.5));
    }
}
