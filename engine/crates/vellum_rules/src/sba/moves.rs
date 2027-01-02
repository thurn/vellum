//! Whether the state-based actions may ask a player about a permanent they put into a graveyard:
//! which of two replacement effects applies to it (see CR 616.1), or in which order several cards
//! go to the bottom of a library instead (see CR 401.4).
//!
//! Implements: none. Reads what the check of its parent module is about to do.

use super::doomed;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{ReplacementKind, Sink};
use crate::state::State;
use crate::table::{Capabilities, Capability, GameTable};

/// Whether this check may stop at such a question, so that it must run on a copy of the state
/// ([`crate::turn::paused_step::replacing_loss`]). It may while a permanent on the battlefield has
/// a replacement of moves that can ask ([`ReplacementKind::MoveChoice`]), or while a lasting effect
/// may have one, and something is about
/// to be put into a graveyard. One AND of the table in a game with no such card.
#[inline]
pub(crate) fn may_ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if !t.replaces_any().replaces(ReplacementKind::MoveChoice) {
        return Ok(false);
    }
    moves(s, t, sink)
}

/// Whether a move to a graveyard that is already known to happen (such as the legend rule) may
/// stop at a replacement question ([`ReplacementKind::MoveChoice`]). One AND of the table in a
/// game with no such card.
#[inline]
pub(crate) fn may_ask_moving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    if !t.replaces_any().replaces(ReplacementKind::MoveChoice) {
        return Ok(false);
    }
    has_choice(s, t, sink)
}

/// [`may_ask_moving`] in a game with such a card.
#[cold]
#[inline(never)]
fn has_choice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    layers::refresh(s, t, sink)?;
    // Or a lasting effect may compete with one that exiles the permanent for good.
    Ok(s.has_lasting_replacements()
        || (s.replacing()).is_some_and(|r| r.replaces(ReplacementKind::MoveChoice)))
}

/// [`may_ask`] in a game with such a card. Deathtouch damage, finished Sagas, the world rule,
/// defeated battles and superseded Roles are read only by the check itself, so in a game with any
/// of them it is taken to have something to move.
#[cold]
#[inline(never)]
fn moves<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<bool, Full> {
    const READ_LATER: Capabilities = Capabilities::any_of([
        Capability::Deathtouch,
        Capability::Saga,
        Capability::WorldRule,
        Capability::Battles,
        Capability::AttachmentStateChecks,
    ]);
    if !has_choice(s, t, sink)? {
        return Ok(false);
    }
    Ok(t.can_any(READ_LATER) || !doomed(s, t).0.is_empty())
}
