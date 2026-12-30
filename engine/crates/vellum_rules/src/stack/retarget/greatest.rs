//! Changing targets as the player whose top card has the greatest mana value chooses.
//!
//! Implements: none. The rule on changing targets belongs to the parent module.

use vellum_card::{Filter, Objects, Players};

use super::{Chooser, choose_new_targets, entry_place, settle};
use crate::actions::reveal::reveal;
use crate::card::Flow;
use crate::casting::NewTargets;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;

/// [`vellum_card::StackEffect::RetargetByGreatestReveal`]: each player reveals the top card of
/// their library, and the one whose card has the greatest mana value may change the targets of the
/// spell or ability `of` names (see CR 115.7d). The cards stay where they are. With no card
/// revealed, or two of them tied for greatest, nothing changes. Players who share a library reveal
/// the same card, so neither of them alone reveals the greatest.
#[cold]
#[inline(never)]
pub(crate) fn by_greatest_reveal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
    silent: &'static Filter,
) -> Flow {
    let place = entry_place(run, of);
    run.carry_out_or_nothing(None)?;
    // "Each player reveals" at once (see CR 101.4), so every card is named before any is shown.
    let revealed: Vec<(Seat, L::Slot)> = (run.in_turn_order(Players::EachPlayer))
        .filter_map(|player| Some((player, run.state().library(player).last().copied()?)))
        .collect();
    for &(player, slot) in &revealed {
        reveal(run.game(), player, slot);
    }
    if !revealed.is_empty() {
        run.count_as_done();
    }
    let game = run.game();
    let values: Vec<_> = (revealed.iter())
        .map(|&(player, slot)| (player, game.state.mana_value(game.table, slot)))
        .collect();
    let greatest = values.iter().map(|&(_, value)| value).max();
    let mut best = values.iter().filter(|&&(_, value)| Some(value) == greatest);
    let (Some(&(winner, _)), None, Some(place)) = (best.next(), best.next(), place) else {
        return Ok(());
    };
    let before = NewTargets::of(run.state(), &run.state().stack()[place]);
    let changed = choose_new_targets(run, winner, place, &mut [])?;
    settle(run, &before, changed, Chooser::Player(winner, Some(silent)))
}
