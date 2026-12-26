//! When the show needs its next frame (docs/vellum-3d.md, "The frame": a frame is drawn only
//! when something moves).

use super::Show;
use super::playing::Playing;
use crate::verbs::throw::throws;
use kit_frame::frame::Wake;
use kit_space::motion::Track;

impl Show {
    /// When the next frame is needed: now while a segment, streak, effect, notice, span's fade,
    /// rising or falling hand card or row's slide is under way or a script waits to start, at
    /// the start of the next segment, effect, notice or fade or the end of the script while all
    /// holds still, and never when nothing plays.
    ///
    /// A span's fades count because a prompt begins and ends its marks and arrows itself, in no
    /// script (`prompts::own`): the eligible marks a priority prompt opens with come up a beat
    /// after the table rests, and without them the table counted as still before they showed.
    #[must_use]
    pub fn wake(&self, now: u64) -> Wake {
        if self.pointer.moving(now, &self.table.data().pointer)
            || self.table.sliding(now)
            || self.table.tray_moving(now)
            || self.table.shown_moving(now)
        {
            return Wake::Now;
        }
        let mut next = None::<u64>;
        let effects = (self.effects.iter()).map(|run| (run.start, run.start + run.duration));
        let notices =
            (self.notices.iter()).map(|announced| (announced.over.from, announced.over.to));
        let fades = (self.lit.open().iter())
            .flat_map(|open| [Some(open.begins), open.ends])
            .flatten()
            .map(|over| (over.from, over.to));
        for (start, end) in effects.chain(notices).chain(fades) {
            if start > now {
                next = Some(next.map_or(start, |next| next.min(start)));
            } else if now < end {
                return Wake::Now;
            }
        }
        match (self.script_wake(now), next) {
            (Wake::Now, _) => Wake::Now,
            (Wake::At(at), Some(next)) => Wake::At(at.min(next)),
            (Wake::At(at), None) => Wake::At(at),
            (Wake::Never, Some(next)) => Wake::At(next),
            (Wake::Never, None) => Wake::Never,
        }
    }

    /// A time until which, when no input arrives, `wake` says `Now` at every instant from `now`
    /// and the playing script neither ends nor changes what the table and HUD show at a step:
    /// the latest end of the segments, streaks, effects, notices and fades under way at `now`,
    /// or that next end or change of the script when it is sooner. It is `now` when nothing is
    /// under way, and it may fall short of when the table comes to rest, since
    /// something that starts later is not counted. A replay that reads no frame until the table
    /// rests skips to it.
    ///
    /// The script's end and changes count because the first frame that finds one can start a
    /// motion of its own, though a segment, an effect or a notice may play on: a prompt opens and
    /// starts its marks once the table has settled, and a badge fades in when a step gives its
    /// player the monarchy.
    #[must_use]
    pub fn busy_until(&self, now: u64) -> u64 {
        let compiling = |playing: &Playing| self.recompiled.is_some() || playing.part.is_some();
        // A script still compiling over frames has no end yet, and one that waits to start
        // starts in the next frame.
        if (self.playing.as_ref()).map_or(!self.waiting.is_empty(), compiling) {
            return now;
        }
        let effects = (self.effects.iter()).map(|run| (run.start, run.start + run.duration));
        let notices =
            (self.notices.iter()).map(|announced| (announced.over.from, announced.over.to));
        let fades = (self.lit.open().iter())
            .flat_map(|open| [Some(open.begins), open.ends])
            .flatten()
            .map(|over| (over.from, over.to));
        let mut until = (effects.chain(notices).chain(fades))
            .filter(|&(from, to)| from <= now && now < to)
            .map(|(_, to)| to)
            .max()
            .unwrap_or(now);
        let Some(playing) = &self.playing else {
            return until;
        };
        let compiled = &playing.compiled;
        let t = playing.clock(now);
        let abilities = compiled.ability_tracks.iter().map(|(_, track)| track);
        let segments = (compiled.tracks.iter().chain(abilities))
            .flat_map(Track::segments)
            .map(|segment| (segment.start, segment.end()));
        let streaks = (compiled.streaks.iter()).map(|run| (run.over.from, run.over.to));
        let script = (playing.update.as_ref()).and_then(|update| update.view.script.as_ref());
        let throws = (script.into_iter())
            .flat_map(|script| throws(script, &compiled.laid, compiled.verbs))
            .map(|(_, over)| (over.from, over.to));
        for (from, to) in segments.chain(streaks).chain(throws) {
            if from <= t && t < to {
                until = until.max(playing.real(to));
            }
        }
        let changes = (compiled.turn_changes.iter().map(|change| change.at))
            .chain(compiled.designation_changes.iter().map(|change| change.at))
            .chain(compiled.speed_changes.iter().map(|change| change.at))
            .chain(compiled.counts.iter().map(|change| change.at))
            .chain(compiled.pile_counts.iter().map(|change| change.at))
            .chain(compiled.zones.iter().map(|change| change.at))
            .chain(compiled.turns.iter().map(|change| change.at))
            .chain(compiled.spans.iter().map(|change| change.over.from));
        let next = changes.filter(|&at| at > t).min().unwrap_or(u64::MAX);
        // The table also stops where a script waits for the player to look at cards.
        let pause = playing.seen_time().unwrap_or(u64::MAX);
        let next = playing.real(next.min(compiled.end)).min(pause);
        until.min(next).max(now)
    }

    /// When the scripts need the next frame, as `wake` says, leaving the effects aside.
    fn script_wake(&self, now: u64) -> Wake {
        let Some(playing) = &self.playing else {
            return if self.waiting.is_empty() {
                Wake::Never
            } else {
                Wake::Now
            };
        };
        if self.recompiled.is_some() {
            return Wake::Now;
        }
        // A private look holds the clock until the player is done with it. This comes before
        // the check for a script still compiling, whose steps past the held clock no frame
        // compiles.
        let pause = playing.seen_time();
        if pause.is_some_and(|pause| pause <= now) {
            return Wake::Never;
        }
        // A script still compiling over frames has no end yet, and `prepare` compiles more of
        // it each frame.
        if playing.part.is_some() {
            return Wake::Now;
        }
        let t = playing.clock(now);
        let compiled = &playing.compiled;
        let mut next = compiled
            .end
            .min(pause.map_or(u64::MAX, |pause| playing.clock(pause)));
        let abilities = compiled.ability_tracks.iter().map(|(_, track)| track);
        for segment in compiled
            .tracks
            .iter()
            .chain(abilities)
            .flat_map(Track::segments)
        {
            if segment.start <= t && t < segment.end() {
                return Wake::Now;
            }
            if segment.start > t {
                next = next.min(segment.start);
            }
        }
        // A thrown card moves over the mat, on no track.
        let script = (playing.update.as_ref()).and_then(|update| update.view.script.as_ref());
        for (_, over) in
            (script.into_iter()).flat_map(|script| throws(script, &compiled.laid, compiled.verbs))
        {
            if over.from <= t && t < over.to {
                return Wake::Now;
            }
            if over.from > t {
                next = next.min(over.from);
            }
        }
        // A streak is drawn on every frame while it runs, though it moves no card.
        for run in &compiled.streaks {
            if run.over.from <= t && t < run.over.to {
                return Wake::Now;
            }
            if run.over.from > t {
                next = next.min(run.over.from);
            }
        }
        // A sound is listed in the first frame at its time, so a frame is due then.
        if let Some(run) = compiled.sounds.get(playing.sounds_given) {
            next = next.min(run.at);
        }
        if next <= t {
            Wake::Now
        } else {
            Wake::At(playing.real(next))
        }
    }
}
