//! `vanish`: the card or ability goes from where it is with no flight. It stays where it was
//! for the whole step, fading as the web interface's `dissolve` does (`Shape::Fading`), and
//! at the step's end it is at its new place, or gone when the act leaves it none. An ability
//! that finishes has a step of no duration and is cut at once. The look of its going (ash,
//! white light, a glow) is the step's effect, drawn apart from this motion.
//!
//! A permanent that a resolving spell or ability destroys is struck by a bolt from it first:
//! the step's timing then names a `launch` and a `hit` phase, the bolt flies from the step's
//! cause to the permanent between them, and the permanent is held where it lies until the bolt
//! lands and fades from then to the step's end.
//!
//! Where an earlier step of the beat moved the card's place in its row, and the card has not got
//! there yet, it moves there first.
//!
//! An airbent token, which ceases to exist, is lifted by the wind and fades out in the air.

use super::{Interval, StepIn, StepOut};
use crate::light::{Flow, StreakRun};
use kit_base::pose::{Curve, Pose, Segment, Shape};
use vellum_protocol::script::{AIRBENT_LIFTS, Subject};

pub const BUILT: bool = true;

/// How long what a card that vanishes made room for takes to close up once it has gone, as a
/// share of the step that took it, where its timing names no time of its own
/// (`StepTiming::closes`): the row closes up only after the card is gone. The web interface's
/// `CLOSES` and `roomIn` in `ui/src/stage/tracks.ts`.
pub const CLOSES: f64 = 0.4;

/// A bolt quickens all the way to what it strikes, as a streak does: the web stage's `into`,
/// `x²`, which this cubic Bezier is exactly.
const QUICKENS: Curve = Curve {
    x1: 1.0 / 3.0,
    y1: 0.0,
    x2: 2.0 / 3.0,
    y2: 1.0 / 3.0,
};

pub fn play(step: &StepIn<'_>, out: &mut StepOut<'_>) {
    super::showcase::put_away(step, out);
    let (Some(subject), Some(from), Some(to)) = (step.subject, step.from, step.to) else {
        return;
    };
    if step.timing.case.as_deref() == Some("airbent") {
        blow_away(step, out, (subject, from));
        return;
    }
    let bolt = bolt_lands(step).zip(step.cause);
    // A row that makes room as this card goes may still owe it a move, one that has not begun
    // or is under way. The card finishes it before it fades: its neighbours move too, and a
    // card held at its old place would lie under one of them.
    let lands = bolt.map_or(step.own.to, |(hit, _)| hit);
    let owed = (step.places.owed(subject, step.own.from))
        .filter(|(over, at)| over.from < lands && at.position != from.position);
    let (mut at, mut to, mut held_from) = (from, to, step.own.from);
    if let Some((over, owed)) = owed {
        let over = Interval {
            from: over.from,
            to: over.to.min(lands),
        };
        let wait = Interval {
            from: step.own.from,
            to: over.from,
        };
        out.segment(subject, Segment::between(from, from, wait, Curve::LINEAR));
        out.segment(subject, super::slide(from, owed, over));
        // A card that leaves the table fades out where the earlier move leaves it. A card
        // with a destination keeps it, even if it coincides with the start of that move.
        if step.places.rest(subject).is_none() {
            to = Pose {
                opacity: to.opacity,
                ..owed
            };
        }
        (at, held_from) = (owed, over.to);
    }
    let mut fades = Interval {
        from: held_from,
        to: step.own.to,
    };
    if let Some((hit, cause)) = bolt {
        out.streak(StreakRun {
            flow: Flow::Bolt,
            from: Some(cause),
            to: subject,
            door: None,
            amount: 1,
            over: Interval {
                from: step.own.from,
                to: hit,
            },
            curve: QUICKENS,
            step: step.number,
        });
        // The permanent is held where it lies while the bolt flies: the first part of the
        // step's motion, which the fading part follows at once.
        let held = Interval {
            from: held_from,
            to: hit,
        };
        out.segment(subject, Segment::between(at, at, held, Curve::LINEAR));
        fades.from = hit;
    }
    out.segment(
        subject,
        Segment {
            shape: Shape::Fading,
            ..Segment::between(at, to, fades, step.curve)
        },
    );
}

/// How far through the rest of its step a token that is airbent stops rising and fades.
const RISEN: f64 = 0.4;

/// When an airbent card or token whose step lasts `own` leaves the table: until then it lies
/// where it was while wind circles it.
pub(crate) fn lifts(own: Interval) -> u64 {
    own.from + share(AIRBENT_LIFTS, own.duration())
}

/// An airbent token or copy of a spell, which ceases to exist as it leaves: it is held while
/// wind circles it, rises as a card does, and fades out at the top.
fn blow_away(step: &StepIn<'_>, out: &mut StepOut<'_>, (subject, from): (Subject, Pose)) {
    let lifts = lifts(step.own);
    let risen = lifts + share(RISEN, step.own.to - lifts);
    let top = super::fly::airlifted(step, from);
    let gone = Pose {
        opacity: 0.0,
        ..top
    };
    for (from, to, over, curve) in [
        (from, from, (step.own.from, lifts), Curve::LINEAR),
        (from, top, (lifts, risen), Curve::EASE_OUT),
        (top, gone, (risen, step.own.to), Curve::LINEAR),
    ] {
        let over = Interval {
            from: over.0,
            to: over.1,
        };
        out.segment(subject, Segment::between(from, to, over, curve));
    }
}

/// `share`, from 0 to 1, of `duration`, a step's length in nanoseconds.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a share from 0 to 1 of a step that lasts about a second"
)]
fn share(share: f64, duration: u64) -> u64 {
    (share.clamp(0.0, 1.0) * duration as f64) as u64
}

/// When the bolt that strikes the step's subject first lands, on the script's clock: the step's
/// `hit` phase, where its timing names a `launch` phase too.
fn bolt_lands(step: &StepIn<'_>) -> Option<u64> {
    let phases = &step.timing.phases;
    phases.iter().find(|phase| phase.name == "launch")?;
    let hit = phases.iter().find(|phase| phase.name == "hit")?;
    Some(step.own.from + share(hit.at, step.own.duration()))
}
