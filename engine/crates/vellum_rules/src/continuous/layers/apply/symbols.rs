//! The mana symbols that a static ability with chroma counts as its layer applies
//! ([`Amount::ManaSymbols`](vellum_card::Amount::ManaSymbols)), and the total mana value of
//! permanents that one counts.
//!
//! Implements: none. Chroma is an ability word, which has no rule of its own (see CR 207.2c).

use vellum_card::words::ColorWords;
use vellum_card::{Colors, Filter, Objects};
use vellum_kernel::derive::Rederive;
use vellum_kernel::static_ability;

use super::Reader;
use super::amounts::{graveyard_scope, read_member};
use super::filtering::passes;
use crate::layout::Layout;
use crate::table::GameTable;

/// Whether the permanent at battlefield position `i` has a mana symbol of one of `colors` in its
/// mana cost ([`Filter::ManaCostHasColor`]).
#[cold]
#[inline(never)]
pub(super) fn has_symbol<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    i: usize,
    colors: ColorWords,
    by: Reader,
) -> bool {
    let colors = colors.read(&by.words);
    vellum_kernel::filter::mana_cost_has_color(s, t, s.battlefield()[i], colors)
}

/// "The number of [color] mana symbols in the mana costs of [objects]". Copy effects alone change a
/// mana cost, before every layer (see CR 613.2a). Of permanents, those the layers so far left the
/// filter accepting, each token of a stack counted, and of cards in graveyards, those the
/// controller after layer 2 names. "Each white mana symbol in its mana cost" is of `member`, one of
/// the permanents the ability affects: each token of a stack gets the bonus of its own cost.
#[cold]
#[inline(never)]
pub(super) fn mana_symbols<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (objects, colors): (&Objects, Colors),
    by: Reader,
    member: Option<L::Slot>,
) -> usize {
    if *objects == Objects::Those {
        return s.mana_symbols_of(t, read_member(member), colors);
    }
    if let Some((scope, filter)) = static_ability::graveyard_cards(objects) {
        let (scope, you) = graveyard_scope(s, scope, by);
        return s.graveyard_mana_symbols(t, (scope, filter), colors, you, &by.words);
    }
    let filter = static_ability::permanents_or_others(objects)
        .expect("the card table refuses the symbols of any other objects");
    let other = matches!(objects, Objects::Other(_));
    (0..s.battlefield().len())
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| {
            let slot = s.battlefield()[i];
            let symbols = s.mana_symbols_on_each(t, slot, colors);
            // "Other" leaves out the permanent with the ability, or one token of its stack.
            if other && by.at == Some(i) {
                symbols - s.mana_symbols_of(t, slot, colors)
            } else {
                symbols
            }
        })
        .fold(0, usize::saturating_add)
}

/// "The total mana value of [permanents]" (see CR 202.3), of those the layers so far left `filter`
/// accepting, each token of a stack counted. Copy effects alone change a mana value, before every
/// layer. `other` leaves out the permanent with the ability, or one token of its stack: Ancient
/// Ooze's "the total mana value of other creatures you control".
#[cold]
#[inline(never)]
pub(super) fn total_mana_value<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    other: bool,
    by: Reader,
) -> usize {
    let total = (0..s.battlefield().len())
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| {
            let slot = s.battlefield()[i];
            let left_out = u64::from(other && by.at == Some(i));
            (s.mana_value(t, slot)).saturating_mul(s.multiplicity(slot) - left_out)
        })
        .fold(0, u64::saturating_add);
    usize::try_from(total).unwrap_or(usize::MAX)
}
