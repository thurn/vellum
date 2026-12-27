//! The dynamic amount of a change to what a spell costs.
//!
//! Implements: none. Counts for the rules the parent module declares.

use vellum_card::{Amount, Face, Players, SpellCost, Types};
use vellum_kernel::layout::{Layout, UnsignedNumber as _};
use vellum_kernel::trackers::Count;

use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::State;
use crate::table::GameTable;

/// The dynamic amount, with the object in `slot` as "this", and as "you" its controller for a
/// reduction and the caster for a tax. `types` are the spell's, for a reduction by shared types,
/// and `cast` its card and face, for one by the cards that share its name: `None` while no card
/// stands for the spell.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn count_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    controller: Seat,
    caster: Seat,
    cast: Option<(L::Slot, &Face)>,
    types: Types,
    change: SpellCost,
) -> Result<u32, Full> {
    match change {
        SpellCost::LessBy(amount)
        | SpellCost::NextLessBy(amount)
        | SpellCost::LessManaForEach((_, amount)) => {
            interpret::amount_for(s, t, slot, controller, *amount)
        }
        SpellCost::MoreBy(&Amount::Tally(
            Players::You,
            vellum_card::Tally::SpellsCast,
            vellum_card::Span::ThisTurn,
        )) => Ok(s
            .counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, caster)
            .to_u32_saturating()),
        SpellCost::MoreBy(amount) => interpret::amount_for(s, t, slot, caster, *amount),
        SpellCost::LessPerSharedCardType(objects) => {
            let theirs = interpret::types_among_for(s, t, slot, controller, *objects);
            Ok(types.intersection(theirs).0.count_ones())
        }
        SpellCost::LessPerSameNameInGraveyard { whose } => Ok(cast.map_or(0, |(spell, face)| {
            super::changes::same_named_in_graveyards(s, t, spell, face, controller, whose)
        })),
        SpellCost::More(_)
        | SpellCost::Less(_)
        | SpellCost::LessForKind(..)
        | SpellCost::AtLeast(_)
        | SpellCost::LessMana(_)
        | SpellCost::LessColoredMana(_)
        | SpellCost::PerExtraTarget(_)
        | SpellCost::Life(_)
        | SpellCost::LessPerTarget(_)
        | SpellCost::LessPerCreatureTarget(_)
        | SpellCost::MorePerTarget(_)
        | SpellCost::LessIfTargetController { .. } => Ok(0),
    }
}
