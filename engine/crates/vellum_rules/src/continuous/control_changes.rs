//! A permanent coming under the control of another player than before, as the abilities that
//! trigger on it see it ([`TriggerEvent::ControlChanges`](vellum_card::TriggerEvent)).
//!
//! Implements: none. Finds the control changes the layer results show (see CR 613.1b).
//!
//! No event says that a permanent changed control: a resolving effect gives a player control
//! of it, and that effect ends, or a static ability begins or stops applying, and only the
//! layer results show who controls it then. So the controller each permanent had is kept
//! ([`State::control_changes`]) and compared where control may have changed: as an instruction
//! that changes it is carried out ([`changed`]), so that a later instruction may move the
//! permanent, and at each check for state-based actions, which comes after anything else that
//! can change it.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::stack::trigger;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether a card of the game has an ability that triggers on a control change.
#[inline]
pub(crate) fn listened(t: &GameTable) -> bool {
    t.listens_anywhere().hears(EventKind::ControlChanged)
}

/// Matches the abilities that trigger on the control changes since the last call, then marks
/// the permanents that changed control as not continuously controlled since their controller's
/// most recent turn began ([`State::note_control_changes`], see CR 302.6). The layer results
/// must be current. A permanent with echo whose controller changed now owes its echo cost (see
/// CR 702.30a), in a game with a card that has echo.
#[cold]
#[inline(never)]
pub(crate) fn note<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if listened(t) {
        let changes: Vec<_> = (s.control_changes())
            .map(|(slot, from)| (s.object_ref(slot), from, s.controller(slot)))
            .collect();
        if !changes.is_empty() {
            trigger::match_control_changes(s, t, &changes)?;
        }
    }
    let echo = t.can(Capability::Echo);
    let reads_turn = t.can(Capability::ReadsControlTurn);
    if !echo && !reads_turn {
        return s.note_control_changes();
    }
    if echo && !reads_turn {
        return crate::keywords::echo::note_control_changes(s, t);
    }
    let changed: Bitboard<L::Slot> = s.control_changes().map(|(slot, _)| slot).collect();
    s.note_control_changes()?;
    for slot in changed.one_per_stack().sorted(|slot| slot) {
        if echo && let Some(permanent) = s.permanent_at(slot) {
            crate::keywords::echo::came_under_control(s, t, permanent)?;
        }
        s.remember_came_under_control(slot)?;
    }
    Ok(())
}

/// Notes the control changes of an instruction that gave players control of permanents, all of
/// them at once, in a game with an ability that triggers on one. One AND in any other game.
#[inline]
pub(super) fn changed<L: Layout>(game: &mut Game<'_, L>) -> Result<(), Full> {
    if listened(game.table) {
        super::layers::refresh(game.state, game.table, game.sink)?;
        note(game.state, game.table)?;
    }
    Ok(())
}
