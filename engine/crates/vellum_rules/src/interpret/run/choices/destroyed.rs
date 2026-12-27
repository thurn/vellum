//! "For each permanent destroyed this way, its controller reveals cards from the top of their
//! library until ..." ([`vellum_card::ChoiceEffect::RevealForDestroyed`]).
//!
//! Implements: none. Revealing and shuffling belong to the actions modules.

use vellum_card::{Filter, Players};

use crate::actions::reveal::reveal;
use crate::actions::shuffle::shuffle_for_players;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::filter::Evaluate;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

/// Each player who controlled a destroyed permanent, in turn order, reveals until a `matching`
/// card once for each of theirs and exiles it (see CR 701.20a). The exiled cards then enter
/// at once, and each of those players shuffles. The outcome is the permanents that entered.
///
/// Out of line: a game without a card that says this never comes here.
#[cold]
#[inline(never)]
pub(super) fn reveal_for_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: Filter,
) -> Result<Outcome<L>, Stop> {
    let mut who = crate::PlayerSet::NOBODY;
    let mut exiled = Bitboard::EMPTY;
    // Shared by every player: with one library for all, the next player goes on past what the
    // last one revealed.
    let mut shown = Bitboard::EMPTY;
    for player in run.in_turn_order(Players::EachPlayer) {
        let hits = (run.registers.destroyed_by.iter())
            .filter(|&&(controller, _)| controller == player)
            .fold(0_u64, |hits, &(_, n)| hits.saturating_add(n));
        if hits == 0 {
            continue;
        }
        who.insert(player);
        let you = run.you();
        let (game, resolution) = run.resolving();
        layers::refresh(game.state, game.table, game.sink)?;
        let words = resolution.words(game);
        let mut left = hits;
        // Read the library anew for each card: revealing a card may fix which card it is.
        while left > 0 {
            let next =
                (game.state.library_cards_from_top(player)).find(|&slot| !shown.contains(slot));
            let Some(slot) = next else { break };
            reveal(game, player, slot);
            shown.insert(slot);
            if matching.matches_x(game.state, game.table, slot, you, &words, 0) {
                let card = Bitboard::single(slot);
                zones::move_all_by(game, player, card, Zone::Exile, Reason::Effect)?;
                exiled.insert(slot);
                left -= 1;
            }
        }
    }
    if who.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    // A card that a replacement effect sent elsewhere is not one of "the exiled cards".
    let cards = exiled & run.state().in_zone(Zone::Exile);
    if !cards.is_empty() {
        let you = run.you();
        zones::put_onto_battlefield_by(run.game(), you, cards)?;
    }
    shuffle_for_players(run, who)?;
    Ok(run.now_in(cards, Zone::Battlefield))
}
