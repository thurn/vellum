//! Creatures divided into a "left" and a "right" pile, and the attackers that only the creatures of
//! one of them may block ([`vellum_card::LeftRight`]). The declaration of blockers reads the labels
//! ([`vellum_card::BlockedBy::OnlyMatchingOrInPile`]).
//!
//! Implements: none. The rules on piles belong to the module that separates a library's cards.

use vellum_card::prompt::Place;
use vellum_card::{Filter, Objects, PileSide, Prompt};

use super::piles;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::SlotId as _;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::state::Zone;
use crate::zones::blocking::defending;
use crate::zones::tokens::reclaim_token_slots;
use crate::zones::tokens::stack::split_one;

/// "Each defending player divides all creatures without flying they control into a "left" pile and
/// a "right" pile."
///
/// The players divide in turn order from the active player, each knowing the piles made before
/// (see [CR 101.4]): "the active player (the player whose turn it is) makes any choices required,
/// then the next player in turn order". Each puts every creature into exactly one pile (see
/// CR 700.3a), by picking those of the left pile: the rest are the right pile. Either may be empty
/// (see CR 700.3d). A player with no such creature is asked nothing.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(super) fn divide<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    // Afterwards the newest division that labels no attacker is this one ([`label_attackers`]).
    game.state.forget_unlabelled_divisions();
    let division = after(game.state.newest_division())?;
    let defenders = run.state().defending_players();
    let order = run.state().players_in_turn_order(defenders);
    let mut divided = Bitboard::EMPTY;
    for player in order {
        let labels = [Place::LeftPile, Place::RightPile];
        let left = piles::next_pile(run, player, player, among, Bitboard::EMPTY, labels, 0)?;
        let right = piles::left(run, player, among, left);
        for (pile, side) in [(left, PileSide::Left), (right, PileSide::Right)] {
            for slot in pile.one_per_stack().sorted(|slot| slot) {
                run.game().state.put_in_pile(slot, division, side)?;
            }
        }
        divided |= left | right;
    }
    Ok(Outcome::acted_on(run.state(), divided))
}

/// The number of the division after the one numbered `newest`.
fn after(newest: u8) -> Result<u8, Full> {
    newest.checked_add(1).ok_or_else(Full::here)
}

/// "For each attacking creature you control, choose "left" or "right.""
///
/// The ability's controller chooses for one attacker after another as the instruction is carried out
/// (see [CR 608.2d]): "the player announces these while applying the effect." The question shows
/// the piles of the player that attacker attacks. They may be empty while another player's are not:
/// an effect can make the creature attack that player later. Where no player has a creature in a
/// pile, either label means the same and nothing is asked. Each token of a stack has a label of
/// its own.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn label_attackers<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attackers: Objects,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let newest = run.state().newest_division();
    // With no creature to divide there are no piles, and the labels still need a number.
    let division = if newest == 0 || run.state().division_labels_attackers(newest) {
        after(newest)?
    } else {
        newest
    };
    loop {
        let all = run.permanents(attackers).slots();
        let game = run.game();
        let waiting = all.filter(|slot| !game.state.has_label_of(slot, division));
        let in_order = game.state.in_game_order(game.table, waiting)?;
        let Some(&attacker) = in_order.iter().next() else {
            break;
        };
        if !game.state.was_divided(division) {
            game.state
                .label_attacker(attacker, division, PileSide::Right)?;
            continue;
        }
        // An attacker whose planeswalker left can still be blocked (see CR 506.4c). With nobody to
        // name, the question shows the piles of the first defending player.
        let Some(defender) = defending(game.state, attacker).or_else(|| {
            let all = game.state.defending_players();
            game.state.players_in_turn_order(all).next()
        }) else {
            break;
        };
        let left = (game.state).left_right_pile(division, defender, PileSide::Left);
        // A stack can hold more tokens than there are free slots. Those that have a label already
        // are alike, so they share a slot again when none is free.
        if game.state.multiplicity(attacker) > 1
            && !L::Slot::pool().any(|slot| game.state.object(slot).zone() == Zone::Nowhere)
        {
            reclaim_token_slots(
                game.state,
                game.table,
                game.sink,
                Bitboard::single(attacker),
            )?;
        }
        let attacker = split_one(game.state, game.sink, attacker)?;
        let number = u16::try_from(attacker.index()).map_err(|_| Full::here())?;
        let prompt = Prompt::label_for_attacker(defender, number);
        let (game, resolution) = run.resolving();
        let side = if choices::choose_pile(game, resolution, you, left, prompt)? {
            PileSide::Left
        } else {
            PileSide::Right
        };
        run.game().state.label_attacker(attacker, division, side)?;
    }
    let labelled = run.permanents(attackers).slots();
    if labelled.is_empty() {
        run.game().state.forget_unlabelled_divisions();
    }
    Ok(Outcome::acted_on(run.state(), labelled))
}
