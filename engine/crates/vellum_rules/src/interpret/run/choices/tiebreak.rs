//! Exiling from the top of each library until one player's card has the greatest mana value.
//!
//! Implements: none. The rule on extra turns belongs to the turns module.

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::turns;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones;
use vellum_card::Players;
use vellum_kernel::event::Reason;

/// [`vellum_card::ChoiceEffect::GreatestExiledTakesExtraTurn`]: each player exiles the top card of
/// their library, and the one whose card has the greatest mana value takes an extra turn after
/// this one (see CR 500.7). The players tied for greatest do it again. A player with no card to
/// exile drops out, so a tie among players with empty libraries gives no one a turn. Each round
/// takes a card from a library, so the rounds come to an end.
#[cold]
#[inline(never)]
pub(super) fn greatest_exiled<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let mut tied: Vec<Seat> = run.in_turn_order(Players::EachPlayer).collect();
    loop {
        // "Each player exiles" at once (see CR 101.4), so every card is named before any moves.
        // Players who share a library each name the next card of it.
        let mut exiling = Vec::new();
        let mut named = Bitboard::EMPTY;
        for &player in &tied {
            let (game, _) = run.resolving();
            let top = (game.state.library_cards_from_top(player)).find(|&s| !named.contains(s));
            if let Some(slot) = top {
                named.insert(slot);
                exiling.push((player, slot));
            }
        }
        let (game, resolution) = run.resolving();
        let you = resolution.entry.controller();
        zones::move_all_by(game, you, named, Zone::Exile, Reason::Exile)?;
        let mut greatest = 0;
        let mut best = Vec::new();
        for (player, slot) in exiling {
            // "If a player fails to exile a card, they can't take the extra turn."
            if game.state.object(slot).zone() != Zone::Exile {
                continue;
            }
            let value = game.state.mana_value(game.table, slot);
            if best.is_empty() || value > greatest {
                greatest = value;
                best.clear();
            }
            if value == greatest {
                best.push(player);
            }
        }
        match best[..] {
            [] => break,
            [winner] => {
                turns::extra_turn_for(run, winner)?;
                break;
            }
            _ => tied = best,
        }
    }
    Ok(Outcome::NOTHING)
}
