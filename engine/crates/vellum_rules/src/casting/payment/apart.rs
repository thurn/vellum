//! Mana that a replacement effect takes in the middle of an event, whatever caused the event: a spell
//! or ability that resolves, a cost being paid or a turn-based action.
//!
//! Implements: none. Pays by the parent module's rules, for a run that may have no resolution.

use vellum_card::{Ability, ManaCost, ObjectAbility};

use super::payable;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::Layout;
use crate::mana;
use crate::resolution::Resolution;
use crate::state::State;
use crate::table::GameTable;

/// Whether `player` can pay `cost` with [`pay_apart`] now.
pub(crate) fn payable_apart<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
) -> Result<bool, Full> {
    let paying = mana::Paying::NOTHING.or_colorless(t, &cost);
    payable(s, t, player, cost, Bitboard::EMPTY, paying)
}

/// `player` pays `cost`, which they can pay ([`payable_apart`]), for `rule`, the replacement ability
/// `ability` of the permanent in `slot`. They may activate mana abilities for it ([`super::pay`]). A
/// question of how to pay goes through the run's record of answers, as the replacement effect's own
/// questions do.
#[cold]
#[inline(never)]
pub(crate) fn pay_apart<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    (slot, ability): (L::Slot, ObjectAbility),
    rule: &'static Ability,
    cost: ManaCost,
) -> Result<(), Full> {
    let of = interpret::subject_of(game.state(), game.table, slot, ability);
    let source = game.state().object_ref(slot);
    let mut resolution = Resolution::of_trigger(&of, rule);
    game.sink.enter_source(|| source);
    let flow = super::pay(game, &mut resolution, player, cost);
    game.sink.leave();
    match flow {
        Ok(()) => Ok(()),
        Err(Stop::Full(full)) => Err(full),
        // With no question the game is over.
        Err(Stop::Pause) => match resolution.question.take() {
            Some(question) => Err(game.sink.asking.stop(question)),
            None => Ok(()),
        },
        Err(Stop::EndTurn | Stop::EndCombatPhase | Stop::RestartGame) => {
            unreachable!("a mana ability cannot end the turn or combat or restart the game")
        }
    }
}
