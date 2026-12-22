//! Opens an output and reports when it needs to be replaced.

use std::time::{Duration, Instant};

use rodio::{ChannelCount, SampleRate, Source};

use super::resume::resume_offset;
use super::{Audio, Thread};

/// How long to wait before retrying a failed device reopen while music is wanted.
const REOPEN_BACKOFF: Duration = Duration::from_millis(250);

/// Minimum interval between journaled stream errors after the initial burst.
#[cfg(not(target_os = "android"))]
const ERROR_LOG_INTERVAL: Duration = Duration::from_secs(5);
/// How many stream errors to record immediately before rate-limiting.
#[cfg(not(target_os = "android"))]
const ERROR_LOG_BURST: u64 = 5;

/// Opens an output on the audio thread.
pub trait Sink: Send + 'static {
    /// Opens a fresh mixer for the current output.
    ///
    /// # Errors
    ///
    /// Returns the reason when there is no usable output.
    fn open(&mut self) -> Result<Box<dyn Mixer>, String>;
}

/// Accepts sources for one open output.
pub trait Mixer {
    /// The format the output mixes. Effects convert to this format before wrapping a stop flag.
    fn format(&self) -> (ChannelCount, SampleRate);

    /// Mixes this source with the sources already playing.
    fn add(&self, source: Box<dyn Source + Send>);

    /// Whether this output was lost or its route changed.
    fn lost(&self) -> bool;
}

pub(super) struct DefaultSink;

#[cfg(not(target_os = "android"))]
struct DeviceMixer {
    sink: rodio::MixerDeviceSink,
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(not(target_os = "android"))]
impl Mixer for DeviceMixer {
    fn format(&self) -> (ChannelCount, SampleRate) {
        (
            self.sink.config().channel_count(),
            self.sink.config().sample_rate(),
        )
    }

    fn add(&self, source: Box<dyn Source + Send>) {
        self.sink.mixer().add(source);
    }

    fn lost(&self) -> bool {
        self.lost.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl Sink for DefaultSink {
    #[cfg(not(target_os = "android"))]
    fn open(&mut self) -> Result<Box<dyn Mixer>, String> {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        use rodio::{CpalErrorKind, DeviceSinkBuilder};

        let lost = Arc::new(AtomicBool::new(false));
        let callback_lost = Arc::clone(&lost);
        let error_log = Arc::new(Mutex::new((0u64, Option::<Instant>::None)));
        // The builder form of open_default_sink lets us install a callback. CPAL reports a
        // reroute or disconnection here. WASAPI reports a default change as StreamInvalidated.
        let mut sink = DeviceSinkBuilder::from_default_device()
            .and_then(|builder| {
                builder
                    .with_error_callback(move |error| {
                        let kind = error.kind();
                        match kind {
                            CpalErrorKind::DeviceChanged
                            | CpalErrorKind::DeviceNotAvailable
                            | CpalErrorKind::StreamInvalidated => {
                                if !callback_lost.swap(true, Ordering::Relaxed) {
                                    vellum_session::journal::warn(
                                        "audio",
                                        "stream_lost",
                                        serde_json::json!({
                                            "kind": format!("{kind:?}"),
                                            "error": error.to_string(),
                                        }),
                                    );
                                }
                            }
                            _ => {
                                eprintln!("vellum: audio stream error: {error}");
                                let now = Instant::now();
                                let mut state = error_log
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                state.0 += 1;
                                let should_log = state.0 <= ERROR_LOG_BURST
                                    || state.1.is_none_or(|last| {
                                        now.duration_since(last) >= ERROR_LOG_INTERVAL
                                    });
                                if should_log {
                                    state.1 = Some(now);
                                    vellum_session::journal::warn(
                                        "audio",
                                        "stream_error",
                                        serde_json::json!({
                                            "kind": format!("{kind:?}"),
                                            "error": error.to_string(),
                                            "count": state.0,
                                        }),
                                    );
                                }
                            }
                        }
                    })
                    .open_sink_or_fallback()
            })
            .map_err(|error| error.to_string())?;
        // Closing the device at the app's end is no news.
        sink.log_on_drop(false);
        Ok(Box::new(DeviceMixer { sink, lost }))
    }

    /// On Android the Kotlin host is to play the sound, since CPAL links `AAudio`, which API
    /// levels 24 and 25 lack. Until it does, the app is silent there.
    #[cfg(target_os = "android")]
    fn open(&mut self) -> Result<Box<dyn Mixer>, String> {
        Err("Android's host does not play sound yet".to_owned())
    }
}

#[cfg(target_os = "linux")]
fn linux_host_name() -> &'static str {
    cpal::default_host().id().name()
}

impl Audio {
    /// Only a permanently muted thread can keep playing offscreen. The desktop host
    /// uses one to check music across updates. Direct calls to the C API have no
    /// `--offscreen` flag, so stop their thread before a frame can open the device.
    pub(crate) fn for_offscreen(self) -> Option<Self> {
        self.muted.then_some(self)
    }
}

impl Thread {
    /// Checks the device before a cue and tries once to open it if needed. Returns whether
    /// it opened a new mixer.
    pub(super) fn open_output(&mut self) -> bool {
        if self.mixer.as_ref().is_some_and(|mixer| mixer.lost()) {
            self.mixer = None;
            self.voices.clear();
            self.copies.fill(0);
            self.fading.clear();
            self.publish(None);
        }
        if self.mixer.is_some() {
            return false;
        }
        let Some(opener) = &mut self.opener else {
            return false;
        };
        match opener.open() {
            Ok(mixer) => {
                let (channels, sample_rate) = mixer.format();
                eprintln!("vellum: audio output opened");
                #[cfg(target_os = "linux")]
                let data = serde_json::json!({
                    "host": linux_host_name(),
                    "channels": channels.get(),
                    "sampleRate": sample_rate.get(),
                });
                #[cfg(not(target_os = "linux"))]
                let data = serde_json::json!({
                    "channels": channels.get(),
                    "sampleRate": sample_rate.get(),
                });
                vellum_session::journal::info("audio", "opened", data);
                self.mixer = Some(mixer);
                self.reopen_at = None;
                self.reported_unavailable = false;
                true
            }
            Err(error) => {
                if !self.reported_unavailable {
                    println!("vellum: no audio device, so the app is silent: {error}");
                    vellum_session::journal::warn(
                        "audio",
                        "unavailable",
                        serde_json::json!({ "error": error }),
                    );
                    self.reported_unavailable = true;
                }
                false
            }
        }
    }

    /// Recovers a lost output during playback polling, so music resumes even when no new
    /// sound effect or track change arrives.
    pub(super) fn poll_output(&mut self) {
        let lost = self.mixer.as_ref().is_some_and(|mixer| mixer.lost());
        let retry = self.mixer.is_none()
            && self.wanted.is_some()
            && self.reopen_at.is_some_and(|at| Instant::now() >= at);
        if !lost && !retry {
            return;
        }
        if self.open_output() {
            self.restart_music();
        } else if self.wanted.is_some() {
            self.reopen_at = Some(Instant::now() + REOPEN_BACKOFF);
        }
    }

    /// Resumes the current variant from where it had reached on a new device. The next
    /// variant can still use the clip prefetched for the old device.
    pub(super) fn restart_music(&mut self) {
        let playing = self.playing.take();
        let Some(music) = self.wanted else {
            return;
        };
        if let Some(playing) = playing.filter(|playing| playing.music == music) {
            let at = resume_offset(
                playing.offset + playing.started.elapsed(),
                playing.clip.seconds(),
            );
            self.play_track(playing.clip, music, playing.variant, Some(at));
            self.poll();
        } else {
            self.ticket += 1;
            self.next = None;
            self.decode_wanted(music);
        }
    }

    /// Writes where the track playing is for `Audio::position`, or that none plays.
    pub(super) fn publish(&self, position: Option<super::Position>) {
        *self
            .position
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = position;
    }
}
