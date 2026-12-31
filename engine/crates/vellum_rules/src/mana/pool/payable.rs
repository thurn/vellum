//! The payability prefilter: whether a player can pay a cost at all, from the funds scan.
//!
//! Implements: none. Checks whether the pool and available sources can cover a cost.

use crate::mana::rich::{Pays, Substitutes};
use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::Sources;
use super::{Funds, Outlets};
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Table};
use crate::mana::remembered::Paying;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The payability prefilter: whether `player` can pay `cost` for what `paying` is for at all.
pub fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let cost = L::payment_cost(cost);
    payable_counting(s, t, player, cost, exclude, paying, Outlets::Count)
}

/// [`payable`] for a payment that offers no outlet (see [`Funds::pays_without_outlets`]).
pub(crate) fn payable_without_outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let cost = L::payment_cost(cost);
    payable_counting(s, t, player, cost, exclude, paying, Outlets::Skip)
}

fn payable_counting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    outlets: Outlets,
) -> Result<bool, Full> {
    let sources = Sources::of(s, t, player, exclude, paying)?;
    pays_from(&sources, s, t, player, cost, exclude, paying, outlets)
}

/// [`payable`] from `sources`, the scan of `player`'s sources for this payment.
pub(crate) fn payable_from<L: Layout>(
    sources: &Sources<L>,
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let cost = L::payment_cost(cost);
    pays_from(sources, s, t, player, cost, exclude, paying, Outlets::Count)
}

#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::inline_always,
    reason = "its one caller in play scans the sources and does nothing else"
)]
#[inline(always)]
fn pays_from<L: Layout>(
    sources: &Sources<L>,
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    outlets: Outlets,
) -> Result<bool, Full> {
    if paying.spends_all_made() {
        return crate::mana::remembered::from_lands::pays(s, t, player, cost, exclude, paying);
    }
    if paying.asks_snow() {
        return crate::mana::snow::pays(sources, s, t, player, cost, exclude, paying);
    }
    let pool = sources.pool(s, player);
    if sources.pays(pool, &Table::filled(0), cost) {
        return Ok(true);
    }
    if !t.can_either(Capability::PricedMana, Capability::ManaChanges) {
        return Ok(false);
    }
    Ok(
        crate::mana::rich::pays_with_sources(s, t, player, cost, sources)?
            || (outlets == Outlets::Count
                && t.can(Capability::PricedMana)
                && crate::mana::rich::pays_through_outlets(s, t, player, cost, exclude, paying)?),
    )
}

/// The most of `phyrexian` Phyrexian symbols `player` can pay with 2 life each, which the
/// checks of a cost with them try one by one, each with the rest of the cost paid with mana
/// (see
/// [CR 107.4f]): "A Phyrexian mana symbol represents a cost that can be paid either with one
/// mana of its color or by paying 2 life." Life is paid only if the player has as much (see CR 119.4), so
/// a player with 1 life pays none. For a spell or an ability that isn't a mana ability, whose cost
/// a rule may keep life from being paid for ([`crate::game::life::pays_to_cast`]).
///
/// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
pub(crate) fn life_symbols<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    phyrexian: u8,
) -> u8 {
    if phyrexian == 0 || !crate::game::life::pays_to_cast(s, t, player) {
        return 0;
    }
    life_symbols_of_action(s, t, player, phyrexian)
}

/// [`life_symbols`] for the cost of a special action.
pub(crate) fn life_symbols_of_action<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    phyrexian: u8,
) -> u8 {
    (0..=phyrexian)
        .rev()
        .find(|&n| crate::game::life::can_pay(s, t, player, 2 * n))
        .unwrap_or(0)
}

impl<L: Layout> Funds<L> {
    /// Whether the cost can be paid by outlets and the permanents that can substitute
    /// for generic mana without making any mana of their own.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pays_with_outlet_substitutes(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: vellum_kernel::layout::PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        substitutes: (Bitboard<L::Slot>, u8),
    ) -> bool {
        self.may_have_rich
            && crate::mana::rich::pays_with_outlets(
                s,
                t,
                self.player,
                cost,
                exclude,
                paying,
                (!substitutes.0.is_empty() && substitutes.1 > 0).then_some(Substitutes {
                    objects: substitutes.0,
                    pays: Pays::Generic(substitutes.1),
                }),
            )
            .unwrap_or_else(|_| crate::mana::approximate::assumed_payable())
    }

    /// Whether the player can pay `cost` for what `paying` is for by activating an outlet and
    /// tapping any of `objects` rather than paying one mana each of the kinds `kinds` gives, with
    /// none of `exclude`: what [`Funds::pays_with_objects`] does not count.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pays_with_outlets_and_objects(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: vellum_kernel::layout::PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        objects: Bitboard<L::Slot>,
        kinds: &dyn Fn(&State<L>, L::Slot) -> u8,
    ) -> Result<bool, Full> {
        Ok(self.may_have_rich
            && crate::mana::rich::pays_with_outlets_and_objects(
                s,
                t,
                self.player,
                cost,
                exclude,
                paying,
                objects,
                kinds,
            )?)
    }
}
