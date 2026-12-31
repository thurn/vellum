//! The reference's reading of the cards in a graveyard whose mana ability exiles them.
//!
//! Implements: none. Reads mana abilities for the brute force over sequences of them.

use super::Activation;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable, is_graveyard_mana};

/// Whether `player` has a card in their graveyard that makes mana there.
pub(in crate::reference) fn has_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    !activations(s, t, player, Bitboard::EMPTY).is_empty()
}

/// Each card in `player`'s graveyard, but those in `exclude`, that makes mana there for a price, as
/// a source the search activates at most once: its cost exiles it.
pub(super) fn activations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
) -> Vec<Vec<Activation>> {
    if !t.can(Capability::GraveyardMana) {
        return Vec::new();
    }
    let mut cards = Vec::new();
    for &slot in s.graveyard(player) {
        if exclude.contains(slot) || crate::reference::payment::mana_locked(s, t, player, slot) {
            continue;
        }
        for (_, a) in s.abilities(t, slot).filter(|(_, a)| is_graveyard_mana(a)) {
            let price = crate::continuous::ability_cost::reduced_mana_at(
                s,
                t,
                player,
                slot,
                a,
                0,
                crate::continuous::ability_cost::Begins::Later,
            );
            let price =
                crate::reference::reference_spends_to_activate(s, t, player, slot).matched(price);
            let made = a.produces();
            let one_kind = made.amount > 1;
            cards.push(vec![Activation::of(
                price,
                &[(
                    crate::mana::recolored_kinds(s, t, player, made.colors),
                    made.amount,
                    one_kind,
                )],
            )]);
        }
    }
    cards
}
