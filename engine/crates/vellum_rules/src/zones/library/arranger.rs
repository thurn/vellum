//! What the player who orders another player's cards goes on knowing.
//!
//! Implements: none. The library's rules are CR 401, the parent module's.

use vellum_card::Players;

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// Of the cards `moving` and the hands they leave, those `arranger` knows now. A card put from a
/// hand into a library unrevealed is forgotten by everyone but its owner, with the rest of that
/// hand, but the player who chose it saw both and still knows them.
#[cold]
#[inline(never)]
pub(super) fn known<L: Layout>(
    run: &mut Run<'_, '_, L>,
    arranger: Seat,
    moving: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let mut seen = moving;
    for player in run.in_turn_order(Players::EachPlayer) {
        let s = run.state();
        let hand = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)));
        if moving.any(|slot| hand.contains(slot)) {
            seen |= hand;
        }
    }
    let s = run.state();
    seen.filter(|slot| s.knows(arranger, slot))
}
