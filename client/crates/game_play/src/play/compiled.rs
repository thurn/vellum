//! The tracks, cues and optional recording that playback receives from the script compiler.
//! A replacement layout must preserve both the poses on screen and the poses in the recording.

use vellum_protocol::script::{SeenCards, Subject};

use super::record::{Plant, Planted, SegmentRecord, StepRecord};
use super::relay;
use super::step::add;
use super::{DesignationChange, SpeedChange, TurnChange};
use crate::beat::Laid;
use crate::hud::counts::CountChange;
use crate::light::{MarkSpan, Span, SpanChange, StreakRun};
use crate::notice::NoticeRun;
use crate::sound::SoundRun;
use crate::verbs::Interval;
use game_table::table::{Objects, PileCount, Turn, ZoneChange, ability_track};
use kit_fx::effects::EffectRun;
use kit_space::motion::{Track, carry_through};

/// A script laid out in time, ready to start.
#[derive(Clone, Debug, Default)]
pub(super) struct Compiled {
    /// One track for each object that moves, by slot. An object whose track is empty stands at
    /// its resting place in the view the table showed before the script.
    pub(super) tracks: Vec<Track>,
    /// One track for each ability on the stack that moves, sorted by number.
    pub(super) ability_tracks: Vec<(u32, Track)>,
    /// The scene objects at rest in the view the script leads to, which the table takes when
    /// the script ends.
    pub(super) finals: Objects,
    /// How long the script lasts on its own clock, in nanoseconds.
    pub(super) end: u64,
    /// The verbs among its steps that are drawn as instant changes, one bit per verb in the order
    /// of `Verb::ALL`.
    pub(super) unbuilt: u32,
    /// Every verb among its steps, built or not, one bit per verb in the order of `Verb::ALL`,
    /// for the host's log of late frames.
    pub(super) verbs: u32,
    /// Every step, as it was laid out, for the interface checks.
    pub(super) steps: Vec<StepRecord>,
    /// Every segment of `tracks`, in the order it was added, with the step that made it.
    pub(super) segments: Vec<SegmentRecord>,
    /// How many of its steps the table played over could not take, each of which made the step
    /// after it place the whole table instead of moving its objects.
    pub(super) unplaced: usize,
    /// Whether it starts over from its view (`Script::reset`), which drops every span shown.
    pub(super) reset: bool,
    /// Whether the table takes its steps at once, with no table before it or with a reset: only
    /// a reset's announcements play (`lay_out`).
    pub(super) immediate: bool,
    /// The spans its verbs begin and end, ordered by when each begins on its clock, and as its steps wrote them
    /// where two begin together.
    pub(super) spans: Vec<SpanChange>,
    /// The streaks its verbs play, ordered by when each begins on its clock, and as its steps wrote them
    /// where two begin together.
    pub(super) streaks: Vec<StreakRun>,
    /// The banners and pills its verbs show, ordered by when each begins on its clock, and as its steps wrote them
    /// where two begin together.
    pub(super) notices: Vec<NoticeRun>,
    /// The effects its steps begin (`StepTiming::effects`), ordered by when each begins on its
    /// clock, and as its steps wrote them where two begin together.
    pub(super) effects: Vec<EffectRun>,
    /// Timed HUD counts in playback order.
    pub(super) counts: Vec<CountChange>,
    /// The steps of the turn its `set` steps begin, ordered by when each begins on its clock.
    pub(super) turn_changes: Vec<TurnChange>,
    /// The designations its `set` steps give players, ordered by when each begins on its clock.
    pub(super) designation_changes: Vec<DesignationChange>,
    /// The speeds its `set` steps give players, ordered likewise.
    pub(super) speed_changes: Vec<SpeedChange>,
    /// The sounds its steps ask for, ordered by when each begins on its clock.
    pub(super) sounds: Vec<SoundRun>,
    /// When cards show the record the script leads to, where a step says, ordered by time.
    pub(super) turns: Vec<Turn>,
    pub(super) pile_counts: Vec<PileCount>,
    /// The zones its steps put cards in, ordered by slot and then time (`ZoneChange`).
    pub(super) zones: Vec<ZoneChange>,
    /// When each of its steps plays, in order, as its beats were laid out; empty when it has no
    /// steps to play (no script, or timings that do not match its steps).
    pub(super) laid: Vec<Laid>,
    /// Each viewer-only pause and the index of its step in `laid`.
    pub(super) seen: Vec<(usize, SeenCards)>,
    /// Room for laying every step out again as the script starts (`relay`), so that doing so
    /// allocates nothing.
    pub(super) scratch: Vec<Laid>,
    /// For each step, when what closed up after it has closed, in milliseconds on the script's
    /// clock, if anything did: its beat lasts until then.
    pub(super) closes: Vec<Option<f64>>,
    /// Whether `Show::relay` shifted this script's times when it started.
    pub(super) relayed: bool,
}

impl Compiled {
    /// Changes the script to hold a fault a test plants, and lays its tracks out again from its
    /// segments. Returns whether the script had a step to plant it on.
    pub(super) fn plant(&mut self, plant: &Plant) -> bool {
        if !plant.apply(&mut self.steps, &mut self.segments) {
            return false;
        }
        if plant.kind == Planted::Mark
            && let Some(index) = plant.step(&self.steps)
            && let Some(slot) = self.steps[index].subject
        {
            let step = &self.steps[index];
            let slot = u16::try_from(slot).expect("a slot fits an object id");
            self.spans.push(SpanChange {
                span: Span::Mark(MarkSpan {
                    mark: vellum_protocol::script::Mark::Selected,
                    on: Subject::Object {
                        slot: vellum_protocol::protocol::ObjectId(slot),
                    },
                }),
                end: vellum_protocol::script::Span::Begin,
                over: Interval {
                    from: step.from,
                    to: step.to,
                },
                step: index,
            });
        }
        self.tracks.clear();
        // A planted jump can start before a segment already in the recording. Rebuild the
        // tracks in time order, keeping the last recorded segment in charge at a shared start.
        let mut by_start: Vec<_> = self.segments.iter().collect();
        by_start.sort_by_key(|record| record.segment.start);
        for record in by_start {
            add(&mut self.tracks, record.slot, record.segment);
        }
        true
    }

    /// Keep the delays applied when playback started before matching poses at script time `t`.
    pub(super) fn resume_from(&mut self, playing: &Self, t: u64) {
        relay::follow(self, playing);
        let old = &playing.tracks;
        for (slot, track) in self.tracks.iter_mut().enumerate() {
            let Some(was) = old.get(slot).filter(|old| !old.segments().is_empty()) else {
                continue;
            };
            let pose = was.pose_at(t);
            carry_through(track.segments_mut(), t, pose);
            // The same segments in the record of the script's segments, in track order.
            if self.segments.iter().any(|record| record.slot == slot) {
                let mut order: Vec<usize> = (0..self.segments.len())
                    .filter(|&index| self.segments[index].slot == slot)
                    .collect();
                order.sort_by_key(|&index| self.segments[index].segment.start);
                let mut segments: Vec<_> = order
                    .iter()
                    .map(|&index| self.segments[index].segment)
                    .collect();
                carry_through(&mut segments, t, pose);
                for (index, segment) in order.into_iter().zip(segments) {
                    self.segments[index].segment = segment;
                }
            }
        }
        for (id, track) in &mut self.ability_tracks {
            let Some(was) = ability_track(&playing.ability_tracks, *id)
                .filter(|old| !old.segments().is_empty())
            else {
                continue;
            };
            carry_through(track.segments_mut(), t, was.pose_at(t));
        }
    }
}
