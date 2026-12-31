//! Which objects can each pay one mana of a cost, where any mana pays the rest of it.
//!
//! Implements: none. Matches objects to the symbols of a cost for `casting::for_objects`.

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;
use vellum_kernel::ids::SlotId;

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::mana::KINDS;
use crate::mana::units::RichSupply;

/// Mana that pays any symbol.
const ANY: u8 = (1 << KINDS) - 1;

/// As many of the objects in `among` as can each pay a different mana of `cost`, those of the first
/// set before those of the second. `kinds` gives the kinds of mana an object may pay, as
/// [`super::Funds::pays_with_objects`] says. Any one of them can be left out and the others still
/// pay.
#[cold]
#[inline(never)]
pub(crate) fn payers<S: SlotId>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    among: [Bitboard<S>; 2],
    kinds: &dyn Fn(S) -> u8,
) -> Bitboard<S> {
    // One unit of any mana for each mana of the cost, which an object takes the place of while
    // the units still pay it.
    let total = cost.generic.to_u64().saturating_add(cost.payment_symbols());
    let mut units = RichSupply::NONE;
    units.add(ANY, i64::try_from(total).unwrap_or(i64::MAX));
    let join = |(units, payers): (RichSupply, Bitboard<S>), slot| {
        if u64::from(payers.one_per_stack().count()) == total {
            return (units, payers);
        }
        let mut with = units;
        with.take(ANY, 1);
        with.add(kinds(slot), 1);
        if with.pays(cost) {
            (with, payers | Bitboard::single(slot))
        } else {
            (units, payers)
        }
    };
    let [first, second] = among;
    second
        .one_per_stack()
        .fold(
            first.one_per_stack().fold((units, Bitboard::EMPTY), join),
            join,
        )
        .1
}
