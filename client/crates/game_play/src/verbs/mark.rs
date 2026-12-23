//! `mark`: a mark on a card, an ability or a player begins or ends. It moves nothing: the step
//! writes a `SpanChange`, which reaches the table's `Lit` at the step's real time, and
//! `light::marks` draws the mark from there until the step that ends it.

use super::{StepIn, StepOut};
use crate::light::SpanChange;

pub const BUILT: bool = true;

pub fn play(step: &StepIn<'_>, out: &mut StepOut<'_>) {
    if let Some(change) = SpanChange::of(step.act, step.own, step.number) {
        out.span(change);
    }
}
