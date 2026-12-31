//! The cost that a player pays who may spend mana of one color as though it were mana of another
//! ([`vellum_card::Governed::SpendColorAsColor`]).
//!
//! Implements: none. It reads what the player could pay, and changes no cost (see CR 609.4b).

use vellum_card::mana::SymbolCount;
use vellum_card::{Colors, ManaColor, ManaCost};
use vellum_kernel::UnsignedNumber;

use super::{SpendsToActivate, spends_for_anything};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Paying, Plans};
use crate::state::State;
use crate::table::GameTable;

/// `cost` as `player` pays it, who may spend mana of `from` as though it were mana of the colors in
/// `to`. A cost whose symbols of those can each be written as a hybrid symbol of the two colors says so itself. Of
/// one that can be paid in several ways ([`ManaCost::ways_with_color_as`]), as `{R/G}` with red or
/// green mana or with white mana, it is the first that the player's mana pays in `paying`, which says
/// what restricted mana may be spent on.
#[cold]
#[inline(never)]
pub(crate) fn way_to_pay<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<N, S>,
    from: ManaColor,
    to: Colors,
    paying: Paying<L>,
) -> ManaCost<N, S> {
    let first = cost.with_color_as(from, to);
    let mut ways = cost.ways_with_color_as(from, to);
    if ways.nth(1).is_none() {
        return first;
    }
    cost.ways_with_color_as(from, to)
        .find(|&way| mana::payable(s, t, player, way, Bitboard::EMPTY, paying).unwrap_or(false))
        .unwrap_or(first)
}

/// Whether `player`, who may spend mana of `from` as though it were mana of another color, first looks for
/// a payment that spends each mana as its own color. Mana of `from` that they have made already is for
/// them to spend, so it may pay for a symbol of the other color at once.
pub(crate) fn own_color_first<L: Layout>(s: &State<L>, player: Seat, from: ManaColor) -> bool {
    s.player(player).unspent_mana_of(from) == 0
}

/// The plans that `find` has for `cost`, which `player` pays for something other than a spell or an
/// ability, where they may spend mana of one color as though it were mana of another, or `None` where
/// they may not. `cost` becomes the cost that the plans pay: as it is if mana of its own colors does
/// ([`own_color_first`]), or else the way to pay it that uses the least.
pub(crate) fn plans<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: &mut ManaCost<N, S>,
    paying: Paying<L>,
    find: &mut dyn FnMut(ManaCost<N, S>) -> Result<Plans<L>, Full>,
) -> Option<Result<Plans<L>, Full>> {
    let SpendsToActivate::ColorAs { from, to } = spends_for_anything(s, t, player) else {
        return None;
    };
    Some(plans_as(s, t, player, cost, (from, to), paying, find))
}

/// [`plans`] where mana of the first of `colors` may be spent as though it were mana of the second ones.
#[cold]
#[inline(never)]
fn plans_as<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: &mut ManaCost<N, S>,
    (from, to): (ManaColor, Colors),
    paying: Paying<L>,
    find: &mut dyn FnMut(ManaCost<N, S>) -> Result<Plans<L>, Full>,
) -> Result<Plans<L>, Full> {
    let (printed, none) = (*cost, Bitboard::EMPTY);
    if own_color_first(s, player, from) {
        let plans = mana::plans_among(s, t, player, cost, &[printed], none, paying, find)?;
        if !plans.is_empty() {
            return Ok(plans);
        }
    }
    let ways: Vec<_> = printed.ways_with_color_as(from, to).collect();
    mana::plans_among(s, t, player, cost, &ways, none, paying, find)
}
