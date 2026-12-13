//! Playing on, in a new version of the library, the music the previous version was playing
//! when the app updated itself (`Audio::resume`): the variant to resume is decoded as soon as
//! the handoff arrives, and starts where the music would have got to had it never stopped.

use std::time::Duration;

use app_screens::screens::Music;

use super::files::{self, Clip};
use super::{Position, Resume, Thread, Use, handoff};

/// The decoding of the track to resume, started when the handoff arrives.
pub(super) enum Early {
    Decoding,
    Ready(Clip),
}

impl Thread {
    /// Keeps where to resume the previous version's music, and starts decoding that variant
    /// now, while the new version loads and draws its first frame. The swap leaves the music
    /// silent until the track is decoded, and decoding a whole track takes a noticeable time.
    /// Only before any music is asked for, so that the variant is never decoded twice.
    pub(super) fn resume_from(&mut self, resume: Resume) {
        self.resume = Some(resume);
        self.release = resume.release;
        let Position { music, variant, .. } = resume.position;
        if self.wanted.is_none() && variant < self.manifest.track(music).variants {
            self.early = Some(Early::Decoding);
            self.decode(music, variant, Use::Resume);
        }
    }

    /// The variant to resume has been decoded: plays it if its music is wanted and was
    /// waiting for it, or keeps it for when it is.
    pub(super) fn early_decoded(&mut self, clip: Clip, variant: usize) {
        if !matches!(self.early, Some(Early::Decoding)) {
            return;
        }
        let Some(resume) = self
            .resume
            .filter(|resume| resume.position.variant == variant)
        else {
            self.early = None;
            return;
        };
        if self.wanted == Some(resume.position.music) && self.playing.is_none() {
            self.early = None;
            self.start(clip, variant);
        } else {
            self.early = Some(Early::Ready(clip));
        }
    }

    /// The variant to resume could not be decoded: the music it was wanted for starts the
    /// next variant of its rotation instead, rather than staying silent.
    pub(super) fn early_failed(&mut self) {
        self.early = None;
        self.resume = None;
        if let Some(music) = self.wanted
            && self.playing.is_none()
            && self.mixer.is_some()
        {
            let n = self.rotate(music);
            self.decode(music, n, Use::Start);
        }
    }

    /// The variant of `music` to resume, if the previous version of the library was playing
    /// one this version has: its rotation then goes on from it.
    pub(super) fn resumed(&mut self, music: Music) -> Option<usize> {
        let resume = self
            .resume
            .map(|resume| resume.position)
            .filter(|resume| resume.music == music)?;
        let count = self.manifest.track(music).variants;
        if resume.variant >= count {
            self.resume = None;
            self.early = None;
            return None;
        }
        let at = files::MUSIC.iter().position(|other| *other == music)?;
        self.rotation[at] = Some((resume.variant + 1) % count);
        Some(resume.variant)
    }
}

/// Where in a clip of `seconds` to start a variant the previous version of the library had
/// played `at` of: as far, or round again from the start when `at` is past its end (a looped
/// variant had played more than once), or the start for a clip of no length.
pub(super) fn resume_offset(at: Duration, seconds: f64) -> Duration {
    if seconds <= 0.0 {
        return Duration::ZERO;
    }
    Duration::from_secs_f64(at.as_secs_f64() % seconds)
}

impl Thread {
    /// Says where the music was when this version of the library stopped it, as `report` says
    /// where the next version resumed it.
    pub(super) fn report_stop(&self) {
        if let Some(playing) = &self.playing {
            let seconds = playing.clip.seconds();
            let at = resume_offset(playing.offset + playing.started.elapsed(), seconds);
            report("stopped", playing.music, playing.variant, at, seconds);
        }
    }
}

/// Logs that `music`'s `variant`, a clip of `seconds`, `happened` (stopped or resumed) `at`
/// this far into it, with the wall clock, which both versions of the library share. The swap
/// check (`native-swap`) reads the two lines to measure how long the music is silent while the
/// app updates itself, and how far the new version's music is from where the old one's would
/// have got to.
pub(super) fn report(happened: &str, music: Music, variant: usize, at: Duration, seconds: f64) {
    eprintln!(
        "vellum: music {happened}: {music:?} variant {variant} at {} ms of {:.0} ms, unix {} ms",
        at.as_millis(),
        seconds * 1000.0,
        handoff::unix_ms()
    );
}
