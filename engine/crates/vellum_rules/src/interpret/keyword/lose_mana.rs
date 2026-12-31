//! "Each player loses all unspent mana" ([`vellum_card::PlayersEffect::LoseUnspentMana`]), and "that
//! player loses all unspent mana and you add the mana lost this way"
//! ([`vellum_card::PlayersEffect::TakeUnspentMana`]).
//!
//! Implements: none. The kernel empties the pool (see CR 106.4) and moves the mana (see CR 106.13).

use vellum_card::Players;
use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::turn::unspent;

/// Empties the mana pool of each of `players`. No step or phase ends, so what keeps mana as those
/// end keeps none of it. The outcome counts the mana that was lost, which
/// [`vellum_card::Amount::ThatMany`] reads, and says that it was done even if there was none.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let mut lost = 0;
    for player in run.in_turn_order(players) {
        let before = run.state().player(player).unspent_mana();
        unspent::lose_all(run.game(), player)?;
        // Mana that becomes another color instead isn't lost.
        lost += before - run.state().player(player).unspent_mana();
    }
    Ok(Outcome {
        number: L::Count::try_from_i64(lost).ok_or(Full::here())?,
        did: true,
        ..Outcome::NOTHING
    })
}

/// Empties the mana pool of each of `players` and puts the mana into the controller's. The outcome of
/// the instruction before is kept.
#[cold]
#[inline(never)]
pub(super) fn take<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let you = run.resolution().controller();
    let source = run.resolution().entry.object();
    for player in run.in_turn_order(players) {
        let game = run.game();
        let taken = unspent::lose_all(game, player)?;
        let sink = &mut *game.sink;
        (game.state).add_taken_mana(you, source, &taken, |added| sink.note(added))?;
    }
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    Ok(run.outcome())
}
