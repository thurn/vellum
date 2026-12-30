//! Control of a player that lasts as long as one spell resolves
//! ([`vellum_card::ControlSpan::ThatSpellResolving`]) or as the rest of one resolution does
//! ([`vellum_card::ControlSpan::ThisResolution`]).
//!
//! Implements: none. The kernel's `effects::control` declares the rules of controlling a player.

use crate::card::Ability;
use crate::decision::{Answers, Decision};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::stack::StackEntry;
use crate::state::State;
use crate::table::GameTable;

use super::Shares;

/// [`super::body`], during which whoever controls a player as this spell resolves does. Control for
/// part of a resolution ends as the resolution does. At a question it goes on: the position the
/// question is asked in is shown to the player who controls the one asked, and is then discarded.
#[allow(
    clippy::too_many_arguments,
    reason = "passes on what the body of a resolution takes"
)]
#[inline]
pub(super) fn body<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    answers: Option<&mut dyn Answers<L>>,
    entry: StackEntry<L>,
    ability: Option<&'static Ability>,
    shares: Shares<L>,
    popped: bool,
) -> Result<Option<Decision<L>>, Full> {
    s.begin_control_of_resolution(entry.spell());
    let ran = super::body(s, t, sink, answers, entry, ability, shares, popped);
    if matches!(ran, Ok(None)) {
        s.end_scoped_control(None);
    }
    ran
}
