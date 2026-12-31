//! Plays one effect: the layers of its sound as one voice.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use kit_frame::frame::Sound;
use rodio::Source;
use rodio::source::UniformSourceIterator;

use super::voices::{self, Ask, Done};
use super::{EffectVoice, GAIN_JITTER_DB, PITCH_JITTER, THEIRS_DB, Thread, from_db};

impl Thread {
    /// Plays an effect at varied pitch and level if it fits the copy and priority limits. Its
    /// layers are one voice, ranked and counted as its first layer's sound says.
    pub(super) fn play(&mut self, sound: Sound) {
        if self.open_output() {
            self.restart_music();
        }
        let Some(mixer) = &self.mixer else {
            self.dropped += 1;
            return;
        };
        let id = usize::from(sound.id.0);
        let layers = self.manifest.layers(id);
        let Some(cue) = layers.first().map(|layer| self.manifest.sounds[layer.base]) else {
            return;
        };
        if self.effects.is_none() || self.levels.effects <= 0.0 {
            return;
        }
        let (channels, sample_rate) = mixer.format();
        self.reap_voices();
        if self.copies[id] >= cue.voices {
            return;
        }

        let ask = Ask {
            cue: sound.id,
            priority: cue.priority(sound.theirs),
        };
        let playing: Vec<_> = self.voices.iter().map(|voice| voice.playing).collect();
        let choice = voices::choose(&[ask], &playing);
        if choice.start.is_empty() {
            return;
        }

        // Every layer strays alike, so that they keep their pitches and levels to each other.
        let jitter_speed = 1.0 + self.jitter() * PITCH_JITTER;
        let jitter_db = self.jitter() * GAIN_JITTER_DB;
        let theirs = if sound.theirs { THEIRS_DB } else { 0.0 };
        let stopped = Arc::new(AtomicBool::new(false));
        let mut sources = Vec::with_capacity(layers.len());
        for layer in layers {
            let base = self.manifest.sounds[layer.base];
            let variant = self.below(base.variants);
            let Some(buffer) = self
                .effects
                .as_ref()
                .and_then(|effects| effects.get(layer.base)?.get(variant))
                .map(|clip| clip.buffer.clone())
            else {
                return;
            };
            let speed = jitter_speed * (layer.pitch / 12.0).exp2();
            let gain = from_db(base.gain + layer.gain + theirs + jitter_db);
            let input = buffer.speed(speed).amplify(self.levels.effects * gain);
            // Convert before wrapping so the mixer's resampler cannot play buffered samples
            // after the stop flag is set.
            let input = UniformSourceIterator::new(input, channels, sample_rate)
                .delay(Duration::from_millis(layer.at_ms.into()));
            sources.push(Done::new(input, Arc::clone(&stopped)));
        }

        if !choice.stop.is_empty() {
            for voice in &self.voices {
                if choice.stop.contains(&voice.playing.id) {
                    voice.stopped.store(true, Ordering::Relaxed);
                }
            }
            self.reap_voices();
        }

        self.voices.push(EffectVoice {
            playing: voices::Playing {
                id: self.next_voice,
                priority: ask.priority,
                started: Instant::now(),
            },
            cue: id,
            stopped,
        });
        self.next_voice += 1;
        self.copies[id] += 1;
        if let Some(mixer) = &self.mixer {
            for source in sources {
                mixer.add(Box::new(source));
            }
        }
    }

    pub(super) fn reap_voices(&mut self) {
        self.voices.retain(|voice| {
            if voice.stopped.load(Ordering::Relaxed) || Arc::strong_count(&voice.stopped) == 1 {
                self.copies[voice.cue] -= 1;
                return false;
            }
            true
        });
    }
}
