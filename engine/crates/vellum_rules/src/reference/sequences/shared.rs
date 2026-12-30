//! The reference's reading of the mana abilities of other players' permanents that any player may
//! activate.
//!
//! Implements: none. Reads mana abilities for the brute force over sequences of them.

use super::Activation;
use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, Limit, ManaCost};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether `player` may activate now a mana ability of a permanent they don't control.
pub(in crate::reference) fn has_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    activations(s, t, player, Bitboard::EMPTY).is_none_or(|all| !all.is_empty())
}

/// Each activation that the counters on such a permanent pay for, as a source that the search uses
/// at most once. `None` for more than it holds.
pub(super) fn activations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
) -> Option<Vec<Vec<Activation>>> {
    let mut found = Vec::new();
    for &slot in s.battlefield() {
        if s.controller(slot) == player || exclude.contains(slot) {
            continue;
        }
        for (ability, a) in s.abilities(t, slot) {
            if a.kind() != AbilityKind::Mana || !a.is_for_others() {
                continue;
            }
            let words = s.ability_words(t, slot, ability);
            let allowed = a.condition().is_none_or(|condition| {
                crate::interpret::holds_for_activator(s, t, slot, player, condition, words)
            });
            if !allowed || crate::reference::payment::mana_locked(s, t, player, slot) {
                continue;
            }
            let limited = s.activation_limit(t, ability, a) != Limit::None;
            let times =
                crate::reference::limits::counter_activations(s, t, slot, ability, a, limited)?;
            if times > crate::reference::UNITS as u64 {
                return None;
            }
            let made = a.produces();
            let once = Activation::of(
                ManaCost::NONE,
                &[(made.colors, made.amount, made.amount > 1)],
            );
            found.extend((0..times).map(|_| vec![once.clone()]));
        }
    }
    Some(found)
}
