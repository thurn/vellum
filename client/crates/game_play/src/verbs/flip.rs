//! A face-down card rises and turns over. A double-faced permanent changes faces under
//! the cover where it lies (UI Conventions, "flip"). Both show the new face at the midpoint.

use super::{Interval, StepIn, StepOut};
use kit_base::pose::{Segment, Shape};

pub const BUILT: bool = true;

pub fn play(step: &StepIn<'_>, out: &mut StepOut<'_>) {
    let (Some(subject), Some(from), Some(to)) = (step.subject, step.from, step.to) else {
        return;
    };
    // The script's final view can be available while earlier steps are still playing.
    let middle = step.own.from + step.own.duration() / 2;
    out.turn(subject, middle);
    // Both printed faces lie face up. Keep the old placement until the new face appears,
    // then follow any change of row (UrGalw_f35w 49:06.5).
    if from.turn == 0.0
        && to.turn == 0.0
        && step.act.object().is_some_and(|o| o.other_face.is_some())
    {
        let slide = Interval {
            from: middle,
            to: step.own.to,
        };
        out.segment(subject, Segment::between(from, to, slide, step.curve));
        return;
    }
    out.segment(
        subject,
        Segment {
            shape: Shape::TurnedOver(step.verbs.flip),
            ..Segment::between(from, to, step.own, step.curve)
        },
    );
}
