//! Where an object is at a time, worked out from the segments it holds (docs/vellum-3d.md,
//! "Determinism": "Positions are functions of time"). Every function here is pure: the same
//! segments and the same time give the same pose, however the frames before it went.

use kit_base::pose::{Curve, Follows, Interval, Pose, Segment, Shape};
use smallvec::SmallVec;

/// The visible fraction of a fade that comes in over `begins` and goes out over `ends`.
/// A zero-length interval changes immediately at its end.
#[must_use]
pub fn visibility(begins: Interval, ends: Option<Interval>, curve: Curve, now: u64) -> f32 {
    let through = |interval: Interval| {
        if now >= interval.to {
            1.0
        } else if now <= interval.from {
            0.0
        } else {
            #[expect(clippy::cast_precision_loss, reason = "a fade's share of its time")]
            let share = (now - interval.from) as f32 / (interval.to - interval.from) as f32;
            curve.ease(share)
        }
    };
    through(begins) * (1.0 - ends.map_or(0.0, through))
}

/// An object's pose at `t`, from its `segments` sorted by start. The latest segment that has
/// begun by `t` decides it, so a segment that begins replaces any still under way. Before
/// the first begins the object stands at that segment's start pose, and with no segments at
/// all it stands at the default pose.
#[must_use]
pub fn pose_at(segments: &[Segment], t: u64) -> Pose {
    if let Some(segment) = segments.iter().rev().find(|segment| segment.start <= t) {
        segment.pose_at(t)
    } else {
        segments
            .first()
            .map_or_else(Pose::default, |first| first.from)
    }
}

/// Re-anchors `segments`, sorted by start, so that the object is at `pose` at `t`, when the
/// table was laid out again during a script (`Segment::through`). The segment under way at `t`
/// passes through `pose`, and each later segment that began where the track had the object
/// begins where the re-anchored track has it instead.
///
/// Without the second part, a segment that begins while the re-anchored one is still under
/// way, such as a `set` step's change that lands a card in flight, kept the start pose from the
/// track before re-anchoring, so the card jumped as that segment began. An Undo that takes the
/// game back to the opening, which holds the hand below the window, lays the table out again in
/// the middle of a card's flight, and the card jumped 16 mm. Allocates nothing.
pub fn carry_through(segments: &mut [Segment], t: u64, pose: Pose) {
    let begun = segments.partition_point(|segment| segment.start <= t);
    let Some(latest) = begun.checked_sub(1) else {
        return;
    };
    let (first, later) = segments[latest..]
        .split_first_mut()
        .expect("a segment has begun");
    let mut before = *first;
    first.through(t, pose);
    let mut after = *first;
    for segment in later {
        let original = *segment;
        if same_place(segment.from, before.pose_at(segment.start)) {
            segment.start_at(after.pose_at(segment.start));
        }
        before = original;
        after = *segment;
    }
}

/// Whether two poses are the same to the eye, to a hundredth of a millimetre.
fn same_place(a: Pose, b: Pose) -> bool {
    const NEAR: f32 = 1e-3;
    a.position.distance(b.position) < 0.01
        && a.rotation.dot(b.rotation).abs() > 1.0 - 1e-6
        && (a.scale - b.scale).abs() < NEAR
        && (a.opacity - b.opacity).abs() < NEAR
        && (a.turn - b.turn).abs() < NEAR
}

/// The number of segments a track holds inline. Local motions added with `push` stay within
/// this limit. A compiled script can keep more future segments with `append`.
pub const SEGMENTS: usize = 16;

/// A track already holds `SEGMENTS` segments and none of them can be dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Full;

/// One object's segments, sorted by start, stored inline for ordinary motions.
#[derive(Clone, Debug, Default)]
pub struct Track {
    segments: SmallVec<[Segment; SEGMENTS]>,
}

impl Track {
    /// The segments it holds, sorted by start.
    #[must_use]
    pub fn segments(&self) -> &[Segment] {
        self.segments.as_slice()
    }

    /// The segments it holds, to change their poses. Their starts must not change, so that
    /// they stay sorted.
    pub fn segments_mut(&mut self) -> &mut [Segment] {
        self.segments.as_mut_slice()
    }

    /// The object's pose at `t` (`pose_at`).
    #[must_use]
    pub fn pose_at(&self, t: u64) -> Pose {
        pose_at(self.segments(), t)
    }

    /// Whether the object is moving at `t`: a segment under way at `t` changes its pose. A
    /// segment that holds the object still does not count.
    #[must_use]
    pub fn moving(&self, t: u64) -> bool {
        (self.segments().iter())
            .any(|segment| segment.start <= t && t < segment.end() && segment.moves())
    }

    /// Whether a step's own act holds the object still at `t` between two of the segments it
    /// moves the object along, for example when a motion pauses before continuing.
    /// Checks for settled objects skip it because its motion is still underway. A pause between two steps, or after a
    /// step's last move, does not count, unless the later step cut the earlier one's act short
    /// (`Track::cut_after`): an attacker that strikes two blockers in turn is held against the
    /// first until it goes for the second.
    #[must_use]
    pub fn paused(&self, t: u64) -> bool {
        let segments = self.segments();
        segments.iter().any(|before| {
            let Some(step) = before.step.filter(|step| step.follows == Follows::Start) else {
                return false;
            };
            if before.end() > t || !before.moves() {
                return false;
            }
            if step.cut {
                return (segments.iter())
                    .find(|after| after.start >= before.end() && after.moves())
                    .is_some_and(|after| t < after.start);
            }
            segments.iter().any(|after| {
                t < after.start
                    && after.moves()
                    && after.step.is_some_and(|after| after.is_with(step))
            })
        })
    }

    /// Whether a segment that changes the object's pose has begun by `t`. Until one has, the
    /// object holds the pose it started the track in, or one only a layer higher or lower
    /// (`Segment::shifts`).
    #[must_use]
    pub fn begun(&self, t: u64) -> bool {
        (self.segments().iter()).any(|segment| segment.start <= t && segment.shifts())
    }

    /// Whether a step's own verb segment that changes the object's pose has begun by `t`, even
    /// if it only changes height above the table, such as a drop straight down in `z`.
    #[must_use]
    pub fn acted(&self, t: u64) -> bool {
        self.segments().iter().any(|segment| {
            segment.start <= t
                && segment.moves()
                && segment
                    .step
                    .is_some_and(|step| step.follows == Follows::Start)
        })
    }

    /// Whether every segment that changes the object's pose has ended by `t`. From then on the
    /// object holds the pose it ends the track in.
    #[must_use]
    pub fn settled(&self, t: u64) -> bool {
        (self.segments().iter()).all(|segment| segment.end() <= t || !segment.shifts())
    }

    /// Whether a step's own act moves the object at `t`: a segment its verb made, or that
    /// brought it to the table or took it away, is under way and moves it more than a layer up
    /// or down (`Segment::shifts`). A segment the object slides along because a step changed
    /// where it rests does not count.
    #[must_use]
    pub fn carried(&self, t: u64) -> bool {
        self.segments().iter().any(|segment| {
            segment.start <= t
                && t < segment.end()
                && segment.shifts()
                && segment
                    .step
                    .is_some_and(|step| step.follows == Follows::Start)
        })
    }

    /// Whether an authored segment carries the object across the scene at `t`. Settling into
    /// an open slot and changing a card's face, size or opacity in place keep their depth
    /// among the surrounding cards. A fading segment (`vanish`) ends at another place but
    /// holds the object where it was until then, so a countered spell crumbles under the
    /// spell that countered it rather than in front of it.
    #[must_use]
    pub fn crossing(&self, t: u64) -> bool {
        self.segments().iter().any(|segment| {
            segment.start <= t
                && t < segment.end()
                && segment
                    .step
                    .is_some_and(|step| step.follows == Follows::Start)
                && segment.shape != Shape::Fading
                && (segment.from.position != segment.to.position || segment.arc != 0.0)
        })
    }

    /// Adds `segment` after every segment that starts no later than it, so that of two that
    /// start together the one added last decides the pose. When the track is full it first
    /// drops the segments that `segment` supersedes (`drop_superseded`), then the segments that
    /// only changed how high the object lies and ended by `now`, except the first
    /// (`drop_layers`), and then those that ended by `now`, all but the latest of them: that
    /// one still gives the pose until the next begins, and no time from `now` on can reach the
    /// others, because a later segment has begun. A segment that has not ended is never
    /// dropped, since a script laid out ahead of time holds segments that lie in the future, so
    /// with none ended a full track refuses the new one.
    ///
    /// # Errors
    ///
    /// `Full` when the track holds `SEGMENTS` segments and at most one of them has ended.
    pub fn push(&mut self, segment: Segment, now: u64) -> Result<(), Full> {
        if self.segments.len() >= SEGMENTS {
            self.drop_superseded(segment.start);
        }
        if self.segments.len() >= SEGMENTS {
            self.drop_layers(now);
        }
        if self.segments.len() >= SEGMENTS {
            self.drop_ended(now);
            if self.segments.len() >= SEGMENTS {
                return Err(Full);
            }
        }
        if self
            .segments
            .last()
            .is_none_or(|last| last.start <= segment.start)
        {
            self.segments.push(segment);
        } else {
            let at = self.segments.partition_point(|s| s.start <= segment.start);
            self.segments.insert(at, segment);
        }
        Ok(())
    }

    /// Appends a compiled segment after the preceding ones. Earlier segments must still play:
    /// compiling a long script could fill a token's track with later slides and discard the
    /// segment that keeps it hidden until it appears.
    pub fn append(&mut self, segment: Segment) {
        debug_assert!(
            self.segments()
                .last()
                .is_none_or(|last| last.start <= segment.start)
        );
        if self.segments.len() == self.segments.capacity() {
            self.drop_superseded(segment.start);
        }
        self.segments.push(segment);
    }

    /// Moves each segment later by what `later` gives for it. A continuous join takes the pose
    /// the preceding segment now reaches at the join, and `reanchored` receives the original
    /// segment and its new start pose. This keeps a delayed flight from jumping back to a
    /// position the card passed while the preceding slide continued. Keeps start order, with
    /// ties in their original order. Allocates nothing.
    pub fn shift(
        &mut self,
        later: impl Fn(&Segment) -> u64,
        mut reanchored: impl FnMut(Segment, Pose),
    ) {
        let mut previous: Option<(Segment, Segment)> = None;
        for segment in self.segments_mut() {
            let original = *segment;
            let delay = later(&original);
            segment.start += delay;
            if let Some((before, shifted)) = previous
                && shifted.start <= segment.start
                && (before.start + delay != shifted.start || before.from != shifted.from)
                && same_place(original.from, before.pose_at(original.start))
            {
                let from = shifted.pose_at(segment.start);
                if !same_place(original.from, from) {
                    segment.start_at(from);
                    reanchored(original, from);
                }
            }
            previous = Some((original, *segment));
        }
        // An insertion sort, which is stable and allocates nothing; the segments are almost
        // always in order already.
        for i in 1..self.segments.len() {
            let mut j = i;
            while j > 0 && self.segments[j - 1].start > self.segments[j].start {
                self.segments.swap(j - 1, j);
                j -= 1;
            }
        }
    }

    /// Drops every segment that begins after `t`, and says whether there was one. Where that
    /// drops the rest of an act under way, the last move left is marked `StepTime::cut`.
    pub fn cut_after(&mut self, t: u64) -> bool {
        if self.segments().last().is_none_or(|last| last.start <= t) {
            return false;
        }
        let kept = self.segments.partition_point(|s| s.start <= t);
        let (left, dropped) = self.segments.split_at_mut(kept);
        if let Some(step) = (left.iter_mut().rev())
            .find(|segment| segment.moves())
            .and_then(|last| last.step.as_mut())
        {
            step.cut |= (dropped.iter())
                .any(|s| s.moves() && s.step.is_some_and(|dropped| dropped.is_with(*step)));
        }
        self.segments.truncate(kept);
        true
    }

    /// Drops every segment after the first that starts at `start`, which a segment added at
    /// `start` supersedes: from `start` on the segment added last decides the pose, and before
    /// `start` none of them has begun, so the pose at no time changes. The first segment stays,
    /// since it gives the pose before any segment begins.
    ///
    /// A `set` step lands each card it places again where it now rests, with a segment that
    /// takes no time. A beat of fifteen `set`s that each clear one token's summoning sickness
    /// gives every card of the token's row fifteen such segments at the same moment. Without
    /// this, they filled the card's track. `drop_ended` then dropped the segment that held the
    /// card where it rested before the script and the slide of an earlier untap, so until the
    /// beat began the card stood where one of its `set`s left it: a pile of tokens at full size
    /// covered a card of the same row still drawn at the smaller size of the steps before.
    fn drop_superseded(&mut self, start: u64) {
        let mut index = 0;
        self.segments.retain(|s| {
            let retain = index == 0 || s.start != start;
            index += 1;
            retain
        });
    }

    /// Drops every segment after the first that ended by `now` and only changed how high the
    /// object lies above the table (`Segment::shifts`). An object that lies in a stack takes one
    /// such segment each time an object joins or leaves the stack, so one that flew to a stack
    /// early in a long script would otherwise fill its track with them. `drop_ended` would then
    /// drop the segments that fly it there, and the object would stand at the end of its flight
    /// from the start of the script. The first segment holds the object where it rested before
    /// the script and stays.
    fn drop_layers(&mut self, now: u64) {
        let mut index = 0;
        self.segments.retain(|s| {
            let retain = index == 0 || s.end() > now || s.shifts();
            index += 1;
            retain
        });
    }

    /// Drops every segment that ended by `now` except the latest of them.
    fn drop_ended(&mut self, now: u64) {
        let Some(kept) = self.segments().iter().rposition(|s| s.end() <= now) else {
            return;
        };
        let mut index = 0;
        self.segments.retain(|s| {
            let retain = index == kept || s.end() > now;
            index += 1;
            retain
        });
    }
}
