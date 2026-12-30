//! Planechase instructions met in a game that isn't a Planechase game.
//!
//! Implements: CR 701.31a, CR 311.7
//!
//! [CR 701.31a](https://yawgatog.com/resources/magic-rules/#R70131a): "A player may planeswalk only
//! during a Planechase game. Only the planar controller may planeswalk."
//!
//! [CR 311.7](https://yawgatog.com/resources/magic-rules/#R3117): "Each plane card has a triggered
//! ability that triggers “Whenever chaos ensues.” These are called chaos abilities."
//!
//! No format supplies a planar deck or an active plane, so no player is offered the choice and
//! there is no plane whose chaos ability could trigger.

use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// "You may planeswalk" and "chaos ensues" outside a Planechase game: nothing happens, and no
/// player is asked.
pub(super) fn nothing_happens<L: Layout>(run: &mut Run<'_, '_, L>) -> Outcome<L> {
    run.outcome()
}
