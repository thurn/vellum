//! Which restricted sources a payment may count.
//!
//! Implements: none. The pool module declares the rules of payability.

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::payable::payable_without_outlets;
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::changes;
use crate::mana::remembered::{Paying, Restricted};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The entries of `restricted` whose mana `paying` accepts, of sources not in `exclude`: one
/// for each source, which taps once, for one of its abilities.
///
/// A source whose mana a live effect changes is left out, as a Damping Sphere turns a Temple's
/// {C}{C} into one {C}: its printed ability does not say how much it makes. The rich path
/// (`mana::rich`), which applies the changes, is always asked after these units say no in such
/// a game: a source a change matches sets [`super::Funds`]' `may_have_rich`.
pub(super) fn usable<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    restricted: &'a [Restricted<L>],
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> impl Iterator<Item = &'a Restricted<L>> {
    let has_changes = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let is_changed = move |r: &Restricted<L>| has_changes && changes::matches_any(s, t, r.slot);
    let accepted = move |r: &Restricted<L>| {
        // Several mana of any one color can't be counted as units of any color each, which
        // would pay {G}{U}: [`pays_by_own_scan`] answers for it.
        !is_several_of_one_color(r)
            && !exclude.contains(r.slot)
            && paying.accepts_made_by(s, t, r)
            && !is_changed(r)
    };
    (restricted.iter().enumerate()).filter_map(move |(i, r)| {
        let first = !restricted[..i]
            .iter()
            .any(|other| other.slot == r.slot && accepted(other));
        (accepted(r) && first).then_some(r)
    })
}

/// Whether `r` makes several mana of one color that its player chooses, as "Add two mana of any
/// one color" does.
const fn is_several_of_one_color<L: Layout>(r: &Restricted<L>) -> bool {
    r.amount > 1 && !r.kinds.is_power_of_two()
}

/// Whether `player` can pay `cost` as the payment's own scan of the sources finds, once the
/// units of [`super::Funds::pays_restricted`] say no. Two things are more than those units can
/// say, so the scan runs only for them: several mana that must all be of one color, from a
/// source [`usable`] leaves out, and, where `amounts`, an unrestricted source whose two mana
/// abilities make different amounts of different kinds, as an Ancient Tomb that is also a
/// Forest does (see CR 605.3a on activating one of them).
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_by_own_scan<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    restricted: &[Restricted<L>],
    amounts: bool,
) -> bool {
    let asked = amounts
        || restricted.iter().any(|r| {
            is_several_of_one_color(r)
                && !exclude.contains(r.slot)
                && paying.accepts_made_by(s, t, r)
        });
    asked
        && payable_without_outlets(s, t, player, cost, exclude, paying)
            // More sources than the layout holds: the payment's own scan widens it.
            .unwrap_or_else(|_| crate::mana::approximate::assumed_payable())
}
