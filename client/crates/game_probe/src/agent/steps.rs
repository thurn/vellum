//! The interface checks that read a script's segments and steps (docs/vellum-3d.md, "Interface
//! checks"): no jumps, rest equals placement, each step played for its timing's duration, every
//! step shown and not crowded. The last two are ports of the web interface's stage audit
//! (`judgeStep` and `crowds` in `ui/scripts/stage-audit.mjs`), with its thresholds, which are in
//! `data/client/audit.json`.
//!
//! All but "every step shown" read the script records alone, with no frame. That one reads a
//! sample of the step's subject from each frame evaluated while the step plays.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;

use glam::Vec2;
use vellum_protocol::protocol::ZoneName;
use vellum_protocol::script::Verb;

use game_play::play::record::{Cause, ScriptRecord, SegmentRecord, StepRecord};
use game_table::table::Camera;
use game_table::table::{Place, labels::OVERLAPPED};
use kit_base::data::Audit;
use kit_base::pose::{Pose, Segment};
use kit_frame::frame::{Frame, Resolved, Role, StateBits};
use kit_probe::agent::motion::{self, Jump, same, seen};
use kit_probe::agent::{Judged, Rule};
use kit_scene::hit::{Coverage, bounds, hit};
use kit_space::motion::pose_at;
use kit_ui::input::{Rect, Size};

/// A fault the segment and step checks found, before the frame that names its objects is
/// known.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub rule: Rule,
    /// The slots of the scene objects it concerns.
    pub slots: Vec<usize>,
    /// The moment, in nanoseconds since the client started.
    pub at: u64,
    /// What is wrong, said of the objects, which the fault's message names before it.
    pub message: String,
}

/// One frame at 60 Hz, in nanoseconds: how far apart two frames can fall, which a measured time
/// is allowed to be off by.
const FRAME: u64 = 16_666_667;

/// `audit.step_ms` in nanoseconds: the shortest motion the eye takes as motion.
#[must_use]
pub fn step_nanoseconds(audit: Audit) -> u64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a threshold of milliseconds"
    )]
    let nanoseconds = (f64::from(audit.step_ms) * 1e6) as u64;
    nanoseconds
}

/// Every segment and step check on each script of `history` that has started.
#[must_use]
pub fn segment_checks(history: &[ScriptRecord], audit: Audit) -> Vec<Found> {
    let mut found = Vec::new();
    for script in history.iter().filter(|script| script.start.is_some()) {
        found.extend(no_jumps(script));
        found.extend(rest_equals_placement(script));
        found.extend(step_times(script));
        found.extend(crowded(script, audit));
    }
    found
}

/// Whether a verb carries its object along a path, so that its object may not jump. The verbs
/// still drawn as instant changes, `set` (which moves nothing) and the verbs that place an object
/// with no path (`appear`, `vanish`) may.
fn travels(verb: Verb) -> bool {
    matches!(verb, Verb::Fly | Verb::Emerge)
}

/// No jumps: where one of an object's segments begins, the object is where the segments before
/// left it, and no segment of a step that carries its object along a path moves it in no time.
/// A change while the object is transparent is no jump: nobody sees it.
#[must_use]
pub fn no_jumps(script: &ScriptRecord) -> Vec<Found> {
    let mut found = Vec::new();
    let mut resumed_at = None;
    for (until, records) in script
        .previous_motion
        .iter()
        .map(|revision| (revision.until, revision.segments.as_slice()))
        .chain(std::iter::once((u64::MAX, script.segments.as_slice())))
    {
        track_jumps(script, records, resumed_at, until, &mut found);
        resumed_at = Some(until);
    }
    found
}

/// Check the starts that played with these tracks. After a re-layout, a flight already under
/// way is anchored at the pose it reached when the layout changed. Its replacement start pose
/// describes that anchor, so comparing it with an earlier segment of the new layout would
/// report a jump at a time when these tracks were not yet in use.
fn track_jumps(
    script: &ScriptRecord,
    records: &[SegmentRecord],
    resumed_at: Option<u64>,
    until: u64,
    found: &mut Vec<Found>,
) {
    for slot in SegmentRecord::slots(records) {
        let track = SegmentRecord::track(records, slot);
        let segments: Vec<Segment> = track.iter().map(|record| record.segment).collect();
        let allows_instant = |index: usize| match track[index].cause {
            Cause::Hold | Cause::Change(_) => true,
            Cause::Verb(step) => !travels(script.steps[step].verb),
            Cause::Slide(_) | Cause::Planted => false,
        };
        for (index, jump) in motion::jumps(&segments, allows_instant) {
            let record = track[index];
            let start = record.segment.start;
            if start < resumed_at.unwrap_or(0)
                || start >= until
                || (resumed_at == Some(start) && matches!(jump, Jump::Start(_)))
            {
                continue;
            }
            let what = cause_text(script, &record);
            let message = match jump {
                Jump::Start(distance) => format!("jumped {distance} mm as {what} began"),
                Jump::ZeroDuration(distance) => {
                    format!("moved {distance} mm in no time, with no path, in {what}")
                }
            };
            found.push(Found {
                rule: Rule::Jump,
                slots: vec![slot],
                at: real(script, record.segment.start),
                message,
            });
        }
    }
}

/// Rest equals placement: when the script ends, every object it moved is where the view it leads
/// to puts it, and an object that view does not show is no longer seen.
#[must_use]
pub fn rest_equals_placement(script: &ScriptRecord) -> Vec<Found> {
    let mut found = Vec::new();
    for slot in script.slots() {
        let segments: Vec<Segment> = script
            .track(slot)
            .iter()
            .map(|record| record.segment)
            .collect();
        let end = pose_at(&segments, script.end);
        let message = match script.finals.get(slot).copied().flatten() {
            Some(rest) if !same(end, rest) => format!(
                "ended the script {} mm from its resting place",
                distance(end, rest)
            ),
            None if seen(end) => {
                "is still seen after the script, though the view it leads to has no place for it"
                    .to_owned()
            }
            _ => continue,
        };
        found.push(Found {
            rule: Rule::RestPlacement,
            slots: vec![slot],
            at: real(script, script.end),
            message,
        });
    }
    found
}

/// Each step is played for the duration its `StepTiming` gives: it lasts that long, and the
/// motion its verb gives each object lasts as long as the step. That motion may be several
/// segments one after another (a card drawn alone flies in, is held and drops): together they
/// last as long as the step, each beginning as the one before it ends.
#[must_use]
pub fn step_times(script: &ScriptRecord) -> Vec<Found> {
    let mut found = Vec::new();
    for (index, step) in script.steps.iter().enumerate() {
        let took = step.to - step.from;
        let slots: Vec<usize> = step.subject.into_iter().collect();
        if took != step.timed {
            found.push(Found {
                rule: Rule::StepTime,
                slots: slots.clone(),
                at: real(script, step.from),
                message: format!(
                    "played {} for {} ms, where its timing gives {} ms",
                    step.describe(),
                    milliseconds(took),
                    milliseconds(step.timed)
                ),
            });
        }
        if !matches!(
            step.verb,
            Verb::Fly | Verb::Appear | Verb::Vanish | Verb::Emerge
        ) {
            continue;
        }
        let records: Vec<&SegmentRecord> = script
            .segments
            .iter()
            .filter(|record| record.cause == Cause::Verb(index))
            .collect();
        let mut moved: Vec<usize> = records.iter().map(|record| record.slot).collect();
        moved.sort_unstable();
        moved.dedup();
        for slot in moved {
            let mut parts: Vec<Segment> = records
                .iter()
                .filter(|record| record.slot == slot)
                .map(|record| record.segment)
                .collect();
            parts.sort_by_key(|segment| segment.start);
            let start = parts[0].start;
            let gap = parts.windows(2).find(|pair| pair[1].start != pair[0].end());
            let lasted = parts.last().map_or(0, Segment::end) - start;
            if let Some(pair) = gap {
                found.push(Found {
                    rule: Rule::StepTime,
                    slots: vec![slot],
                    at: real(script, pair[0].end()),
                    message: format!(
                        "stood still for {} ms between two parts of its motion in {}",
                        milliseconds(pair[1].start.saturating_sub(pair[0].end())),
                        step.describe()
                    ),
                });
            } else if lasted != took {
                found.push(Found {
                    rule: Rule::StepTime,
                    slots: vec![slot],
                    at: real(script, start),
                    message: format!(
                        "moved for {} ms in {}, which lasts {} ms",
                        milliseconds(lasted),
                        step.describe(),
                        milliseconds(took)
                    ),
                });
            }
        }
    }
    found
}

/// Not crowded: no more than `audit.crowded` different moves begin within `audit.step_ms` of one
/// another in one beat. Cards making the same move together read as one move.
#[must_use]
pub fn crowded(script: &ScriptRecord, audit: Audit) -> Vec<Found> {
    let window = step_nanoseconds(audit);
    let mut found = Vec::new();
    let beats = script
        .steps
        .iter()
        .map(|step| step.beat)
        .max()
        .map_or(0, |b| b + 1);
    for beat in 0..beats {
        let mut moves: Vec<&StepRecord> = script
            .steps
            .iter()
            .filter(|step| step.beat == beat && step.key.is_some())
            .collect();
        moves.sort_by_key(|step| step.from);
        let mut first = 0;
        while first < moves.len() {
            let start = moves[first].from;
            let group: Vec<&StepRecord> = moves[first..]
                .iter()
                .take_while(|step| step.from - start < window)
                .copied()
                .collect();
            let mut kinds = Vec::new();
            for step in &group {
                if !kinds.contains(&step.key) {
                    kinds.push(step.key);
                }
            }
            #[expect(clippy::cast_precision_loss, reason = "a handful of moves")]
            if kinds.len() as f32 > audit.crowded {
                let steps: Vec<String> = group.iter().map(|step| step.describe()).collect();
                found.push(Found {
                    rule: Rule::Crowded,
                    slots: group.iter().filter_map(|step| step.subject).collect(),
                    at: real(script, start),
                    message: format!(
                        "make {} different moves that began within {} ms in beat {}: {}",
                        kinds.len(),
                        audit.step_ms,
                        beat + 1,
                        steps.join(", ")
                    ),
                });
            }
            first += group.len();
        }
    }
    found
}

/// Where on a card `sample` looks for it on screen, as shares of its box's width and height
/// (`points` in `ui/scripts/audit.mjs`).
const ON_SCREEN_POINTS: [(f32, f32); 5] =
    [(0.5, 0.5), (0.2, 0.2), (0.8, 0.2), (0.2, 0.8), (0.8, 0.8)];

/// The scene object in `slot` as one frame shows it, for "every step shown".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// The frame's moment, in nanoseconds since the client started.
    pub t: u64,
    pub rect: Rect,
    /// Whether a player sees it: inside the window, at least half uncovered and not
    /// transparent.
    pub seen: bool,
    /// What kept it from being seen, if something did.
    pub hidden: Option<&'static str>,
}

fn is_card_element(element: &Resolved) -> bool {
    element.role == Role::Card
        && matches!(
            Place::in_frame(element.place),
            Some(Place::Card { .. } | Place::SharedPile(_))
        )
}

fn build_card_map(frame: &Frame) -> BTreeMap<u32, u32> {
    let mut index_map = BTreeMap::new();
    for (index, element) in frame.resolved.iter().enumerate() {
        if is_card_element(element)
            && let Ok(index) = u32::try_from(index)
        {
            index_map.entry(element.id.0).or_insert(index);
        }
    }
    index_map
}

/// The index of the card element of the scene object in `slot`, if the frame draws it.
#[must_use]
pub fn card_of(frame: &Frame, slot: usize) -> Option<u32> {
    let id = u32::try_from(slot).ok()?;
    frame
        .resolved
        .iter()
        .position(|element| element.id.0 == id && is_card_element(element))
        .and_then(|index| u32::try_from(index).ok())
}

/// Card element lookup state for a single replay frame.
///
/// The first lookup scans `frame.resolved` directly without allocating. A lookup for a
/// second distinct slot builds a map from object slot to its first matching card element
/// index once for the remainder of the frame.
enum CardLookup {
    Empty,
    Single { slot: usize, index: Option<u32> },
    Indexed(BTreeMap<u32, u32>),
}

/// The frame shared by the card checks and all the step samples at one replay time.
pub struct Visibility<'a> {
    frame: &'a Frame,
    opening: OnceCell<bool>,
    cards: RefCell<CardLookup>,
    coverage: RefCell<Option<Coverage<'a>>>,
}

impl<'a> Visibility<'a> {
    #[must_use]
    pub fn new(frame: &'a Frame) -> Self {
        Self {
            frame,
            opening: OnceCell::new(),
            cards: RefCell::new(CardLookup::Empty),
            coverage: RefCell::new(None),
        }
    }

    #[must_use]
    pub fn frame(&self) -> &'a Frame {
        self.frame
    }

    /// The index of the first card element of the scene object in `slot`, if the frame
    /// draws it. Reuses lookups made through this `Visibility` for the same frame.
    #[must_use]
    pub fn card_of(&self, slot: usize) -> Option<u32> {
        let mut cards = self.cards.borrow_mut();
        match &*cards {
            CardLookup::Empty => {
                let index = card_of(self.frame, slot);
                *cards = CardLookup::Single { slot, index };
                index
            }
            CardLookup::Single {
                slot: cached_slot,
                index,
            } if *cached_slot == slot => *index,
            CardLookup::Single { .. } => {
                let index_map = build_card_map(self.frame);
                let found = u32::try_from(slot)
                    .ok()
                    .and_then(|id| index_map.get(&id).copied());
                *cards = CardLookup::Indexed(index_map);
                found
            }
            CardLookup::Indexed(index_map) => u32::try_from(slot)
                .ok()
                .and_then(|id| index_map.get(&id).copied()),
        }
    }

    /// The opening shows the hands dealt, the mulligans and the cards put back in
    /// place of the table's steps. Only scan the frame if a check needs this answer.
    #[must_use]
    pub fn opening_up(&self) -> bool {
        *self.opening.get_or_init(|| {
            self.frame.resolved.iter().any(|element| {
                element.role == Role::Region
                    && self.frame.name(element.name) == game_hud::screens::opening::SCREEN_NAME
            })
        })
    }
}

/// The scene object in `slot` as the frame at `t` in a window of `size` shows it.
#[must_use]
pub fn sample(
    visibility: &Visibility<'_>,
    slot: usize,
    t: u64,
    size: Size,
    audit: Audit,
) -> Option<Sample> {
    let frame = visibility.frame;
    let index = visibility.card_of(slot)?;
    let element = &frame.resolved[index as usize];
    let rect = bounds(element);
    let hidden = if visibility.opening_up() {
        None
    } else {
        hidden_by_table(visibility, index, rect, size, audit)
    };
    Some(Sample {
        t,
        rect,
        seen: hidden.is_none(),
        hidden,
    })
}

fn hidden_by_table(
    visibility: &Visibility<'_>,
    index: u32,
    rect: Rect,
    size: Size,
    audit: Audit,
) -> Option<&'static str> {
    let frame = visibility.frame;
    let element = &frame.resolved[index as usize];
    // On screen when any of five points of it is, as the web interface's audit measures it: its
    // centre and the points a fifth of the way in from each corner. A card held partly past an
    // edge of the window, as the opponent's hand is, is on screen.
    let inside = ON_SCREEN_POINTS.iter().any(|&(x, y)| {
        let point = Vec2::new(rect.x + rect.width * x, rect.y + rect.height * y);
        point.x >= 0.0 && point.y >= 0.0 && point.x <= size.width && point.y <= size.height
    });
    if !inside {
        return Some("outside the window");
    }
    if element.opacity <= audit.transparent {
        return Some("transparent");
    }

    // Both the pile and the moving batch use the card at the same point.
    let moving = element.state.has(StateBits::MOVING);
    let centre = Vec2::new(rect.x + 0.5 * rect.width, rect.y + 0.5 * rect.height);
    let top = hit(frame, centre).map(|i| &frame.resolved[i as usize]);
    // A buried copy is shown when the pile's visible top shows its face. A collapsed
    // battlefield row hides the pile count, so use the face and the deliberate overlap
    // to distinguish a copy from a different card that the row hides. A crowded row also draws
    // its cards one by one, each half over the one before it: ten Treasures made at once rest
    // so, and each shows its near half beside the same face.
    let overlapped_alone = element.count == 1 && element.state.has(OVERLAPPED);
    let shown_by_pile = (element.count == 0 || overlapped_alone)
        && top.is_some_and(|top| {
            let same_face_in_collapsed_row = top.count == 1
                && element.state.has(OVERLAPPED)
                && element.face.is_some()
                && top.face == element.face;
            top.role == Role::Card
                && top.place == element.place
                && top.opacity > audit.transparent
                && frame.name(top.name) == frame.name(element.name)
                && (top.count > 1 || same_face_in_collapsed_row)
        });
    // A card flying with others to the same place, as a hand and a graveyard shuffled into a
    // library do, is shown by the card of its batch that covers it: the batch is seen moving
    // as one, as a buried copy is seen in its pile.
    let shown_by_batch = moving
        && top.is_some_and(|top| {
            top.state.has(StateBits::MOVING)
                && top.role == element.role
                && top.place == element.place
                && top.opacity > audit.transparent
        });
    // Several tokens made at once land on one pile one after another. The copy arriving on
    // the pile covers the card there for a moment and shows the same face.
    let shown_by_arrival = !moving
        && element.face.is_some()
        && top.is_some_and(|top| {
            top.state.has(StateBits::MOVING)
                && top.role == Role::Card
                && top.place == element.place
                && top.face == element.face
                && top.opacity > audit.transparent
                && frame.name(top.name) == frame.name(element.name)
        });
    if !shown_by_pile
        && !shown_by_arrival
        && !shown_by_batch
        && visibility
            .coverage
            .borrow_mut()
            .get_or_insert_with(|| Coverage::new(frame))
            .covered_more_than(index, 1.0 - audit.seen)
    {
        Some("covered")
    } else {
        None
    }
}

/// Whether the step numbered `number` of `script` moves its subject from a place on the window
/// back to the same place: its subject's first segment for the step's verb starts, and its last
/// ends, within `audit.step_points` of each other on the window `camera` shows. "Every step
/// shown" does not judge such a step, as it does not judge a card that moves within its zone
/// between two places out of view. A flight from a graveyard to exile must still show the
/// card leaving the graveyard, even on a phone where the two piles share a position.
#[must_use]
pub fn rests_in_place(script: &ScriptRecord, number: usize, camera: &Camera, audit: Audit) -> bool {
    let Some(step) = script.steps.get(number) else {
        return false;
    };
    let Some(subject) = step.subject else {
        return false;
    };
    if step.verb == Verb::Fly
        && step.key.is_some_and(|key| {
            key.from == Some(ZoneName::Graveyard) && key.to == Some(ZoneName::Exile)
        })
    {
        return false;
    }
    let mut own = script
        .segments
        .iter()
        .filter(|record| record.slot == subject && record.cause == Cause::Verb(number));
    let Some(first) = own.next() else {
        return false;
    };
    let last = own.next_back().unwrap_or(first);
    let start = camera.to_screen(first.segment.from.position);
    let end = camera.to_screen(last.segment.to.position);
    start.distance(end) < audit.step_points
}

/// Every step shown: what a step concerns is seen while it plays, and a step whose verb gives its
/// subject time to travel moves it at least `audit.step_points` over at least `audit.step_ms`,
/// or half the step if that is shorter; a subject that jumps instead is a fault. `from` and `to`
/// are when the step begins and ends, in real time, and `samples` its subject in each frame
/// evaluated from `from` until (not including) `audit.step_ms` after `to`, in order. Only `fly`,
/// `emerge` and `appear` are judged: the other verbs place their subject with no path, are
/// drawn as instant changes, or move no card.
#[must_use]
pub fn step_shown(
    step: &StepRecord,
    from: u64,
    to: u64,
    samples: &[Sample],
    audit: Audit,
) -> Option<String> {
    step.subject?;
    let took = to.saturating_sub(from);
    match step.verb {
        Verb::Appear => {
            // Read once it is whole, for as long as a move must take to be seen. The window is
            // open at its far end, which is no check time of its own: what is first seen there,
            // a frame at every tick would not see within it.
            let whole: Vec<&Sample> = samples
                .iter()
                .filter(|sample| sample.t >= to && sample.t < to + step_nanoseconds(audit))
                .collect();
            if whole.is_empty() || whole.iter().any(|sample| sample.seen) {
                return None;
            }
            let why = whole
                .last()
                .and_then(|sample| sample.hidden)
                .unwrap_or("nowhere");
            Some(format!("came to be {why} in {}", step.describe()))
        }
        Verb::Fly | Verb::Emerge => {
            if took == 0 {
                return None;
            }
            let path: Vec<&Sample> = samples
                .iter()
                .filter(|sample| sample.t >= from && sample.t <= to)
                .collect();
            let stays = step.key.is_some_and(|key| key.from == key.to);
            let Some(origin) = path.first() else {
                // A card that moves within its zone between two places out of view, as one in a
                // scrolled row's hidden part moves to that row's end, is never drawn: nothing the
                // viewer can see changes.
                return (!stays).then(|| format!("was drawn in no frame of {}", step.describe()));
            };
            let visible = path.iter().filter(|sample| sample.seen).count();
            #[expect(clippy::cast_precision_loss, reason = "a count of frames")]
            let unseen = (visible as f32) < path.len() as f32 * audit.seen;
            let reach = path
                .iter()
                .map(|sample| apart(sample.rect, origin.rect))
                .fold(0.0, f32::max);
            // The card is moving from its first frame that is off where it began until its last
            // frame that is not yet where it ends. Judging each frame against the one before it
            // would count only the fast middle of an eased move: a short move spends its first and
            // last tenth of a second under a point per frame, which the viewer still sees as part
            // of the move.
            let end = path.last().map_or(origin.rect, |sample| sample.rect);
            // On a short flight, a fixed one-point margin would discard much of the motion.
            // Measure from at most a tenth of the distance at either end instead.
            let margin = 1.0_f32.min(reach * 0.1);
            let left = path
                .iter()
                .find(|sample| apart(sample.rect, origin.rect) >= margin);
            let arrived = path
                .iter()
                .rev()
                .find(|sample| apart(sample.rect, end) >= margin);
            let moving = match (left, arrived) {
                (Some(first), Some(last)) if last.t >= first.t => {
                    let before = path
                        .iter()
                        .rev()
                        .find(|sample| sample.t < first.t)
                        .map_or(first.t, |sample| sample.t);
                    last.t - before
                }
                _ => 0,
            };
            if reach < audit.step_points {
                return (!stays).then(|| format!("did not move in {}", step.describe()));
            }
            if unseen {
                let why = most_hidden(&path);
                return Some(format!(
                    "was seen in {visible} of {} frames of {}, mostly {why}",
                    path.len(),
                    step.describe()
                ));
            }
            let least = step_nanoseconds(audit).min(took / 2);
            if took >= step_nanoseconds(audit) && moving + FRAME < least {
                return Some(format!(
                    "moved {} points in {} ms of the {} ms of {}",
                    reach.round(),
                    milliseconds(moving),
                    milliseconds(took),
                    step.describe()
                ));
            }
            None
        }
        _ => None,
    }
}

/// Whether [`step_shown`] is certain to pass a step whose `samples` hold every frame so far and
/// will hold the last of the `ticks` frames due from `from` to `to`, whatever the frames between
/// show. A replay stops sampling the step then.
///
/// An appearance passes on the first whole frame that sees it. A move passes once the frames that
/// saw it are enough even if no later one does, and it has moved far enough for long enough:
/// frames left out can only shorten the distance and the time measured, never lengthen them. Past
/// ten points the margin at either end no longer grows with the distance, so where the motion
/// begins is fixed.
#[must_use]
pub fn settled(
    step: &StepRecord,
    (from, to): (u64, u64),
    ticks: usize,
    samples: &[Sample],
    audit: Audit,
) -> bool {
    if step.verb == Verb::Appear {
        let whole = to..to + step_nanoseconds(audit);
        return samples.iter().any(|s| s.seen && whole.contains(&s.t));
    }
    let path = || samples.iter().filter(|s| (from..=to).contains(&s.t));
    let (Some(origin), Some(latest)) = (path().next(), path().next_back()) else {
        return false;
    };
    let visible = path().filter(|sample| sample.seen).count();
    #[expect(clippy::cast_precision_loss, reason = "a count of frames")]
    let unseen = (visible as f32) < ticks as f32 * audit.seen;
    let far = |sample: &&Sample, points| apart(sample.rect, origin.rect) >= points;
    if unseen || !path().any(|sample| far(&sample, audit.step_points.max(10.0))) {
        return false;
    }
    let took = to.saturating_sub(from);
    let least = step_nanoseconds(audit).min(took / 2);
    let still = path().take_while(|sample| !far(sample, 1.0)).last();
    took < step_nanoseconds(audit)
        || latest.t - still.map_or(from, |sample| sample.t) + FRAME >= least
}

/// What most often kept the samples in `path` from being seen.
fn most_hidden(path: &[&Sample]) -> &'static str {
    let reasons: Vec<&'static str> = path.iter().filter_map(|sample| sample.hidden).collect();
    reasons
        .iter()
        .copied()
        .max_by_key(|reason| reasons.iter().filter(|other| *other == reason).count())
        .unwrap_or("seen")
}

/// How far apart two boxes of one element are: their centres, or their sizes, which a turn or a
/// change of zone changes.
fn apart(a: Rect, b: Rect) -> f32 {
    let centre = |r: Rect| r.centre();
    centre(a)
        .distance(centre(b))
        .max((a.width - b.width).abs())
        .max((a.height - b.height).abs())
}

/// What made a segment, for a fault's words.
fn cause_text(script: &ScriptRecord, record: &SegmentRecord) -> String {
    match record.cause {
        Cause::Hold => "the hold before its first move".to_owned(),
        Cause::Verb(step) => script.steps[step].describe(),
        Cause::Slide(step) => format!(
            "the slide that makes room for {}",
            script.steps[step].describe()
        ),
        Cause::Change(step) => format!("the change of {}", script.steps[step].describe()),
        Cause::Planted => "a planted segment".to_owned(),
    }
}

/// The real time of `t` on `script`'s clock. Only scripts that have started are checked.
fn real(script: &ScriptRecord, t: u64) -> u64 {
    script.real(t).unwrap_or_default()
}

/// How far apart two poses' positions are, in whole millimetres.
fn distance(a: Pose, b: Pose) -> f32 {
    a.position.distance(b.position).round()
}

/// Nanoseconds as whole milliseconds, rounded to the nearest.
fn milliseconds(nanoseconds: u64) -> u64 {
    (nanoseconds + 500_000) / 1_000_000
}

/// Counts what the segment and step checks (`steps::segment_checks`) judge in `script`.
pub fn count_script(tally: &mut Judged, script: &ScriptRecord) {
    if script.start.is_none() {
        return;
    }
    tally.add(Rule::Jump, script.segments.len());
    tally.add(Rule::RestPlacement, script.slots().len());
    tally.add(Rule::StepTime, script.steps.len());
    tally.add(
        Rule::Crowded,
        script
            .steps
            .iter()
            .filter(|step| step.key.is_some())
            .count(),
    );
}
