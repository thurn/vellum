//! The dynamic amount of a change to what a spell costs.
//!
//! Implements: none. Counts for the rules the parent module declares.

use vellum_card::{Amount, Face, Filter, Players, SpellCost, Types, Words};
use vellum_kernel::layout::{Layout, UnsignedNumber as _};
use vellum_kernel::trackers::Count;

use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::State;
use crate::table::GameTable;

/// `change` for `caster` as the turn is now: an increase except during the caster's turn
/// ([`SpellCost::MoreOffTurn`]) is one by its mana, or by none. Any other change is as it is.
#[inline]
pub(super) fn this_turn<L: Layout>(s: &State<L>, caster: Seat, change: SpellCost) -> SpellCost {
    if let SpellCost::MoreOffTurn(n) = change {
        SpellCost::More(off_turn(s, caster, n))
    } else {
        change
    }
}

fn off_turn<L: Layout>(s: &State<L>, caster: Seat, n: u8) -> u8 {
    if s.turn().active() == caster { 0 } else { n }
}

/// Whether `change` is the same for every spell the player casts, whatever cost they announce, and
/// needs neither the permanent that makes the rule nor the spell's targets to be read.
pub(super) const fn is_fixed(change: SpellCost) -> bool {
    !change.counts_targets()
        && !matches!(
            change,
            SpellCost::LessForKind(..)
                | SpellCost::LessForBuyback(_)
                | SpellCost::MoreForKind(..)
                | SpellCost::LessBy(_)
                | SpellCost::LessByForKind(..)
                | SpellCost::NextLessBy(_)
                | SpellCost::MoreBy(_)
                | SpellCost::LessManaForEach(_)
                | SpellCost::LessPerSharedCardType(_)
                | SpellCost::LessPerSameNameInGraveyard { .. }
        )
}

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
        | SpellCost::LessByForKind(_, amount)
        | SpellCost::NextLessBy(amount)
        | SpellCost::LessManaForEach((_, amount)) => {
            interpret::amount_for(s, t, slot, controller, *amount)
        }
        SpellCost::NextAffinity(permanents) => Ok(affinity(s, t, caster, permanents)),
        SpellCost::MoreBy(&Amount::Tally(
            Players::You,
            vellum_card::Tally::SpellsCast,
            vellum_card::Span::ThisTurn,
        )) => Ok(s
            .counted(t, Count::SpellsCast, vellum_card::Span::ThisTurn, caster)
            .to_u32_saturating()),
        SpellCost::MoreOffTurn(n) => Ok(off_turn(s, caster, n).into()),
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
        | SpellCost::LessForBuyback(_)
        // Counted as it is added (`started`).
        | SpellCost::NextUndaunted
        | SpellCost::MoreForKind(..)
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

/// How many of the permanents `caster` controls `permanents` accepts, as the spell's total cost is
/// determined: what an affinity that a resolved effect gave the spell takes off its cost
/// ([`SpellCost::NextAffinity`]). A stack of identical tokens counts each token.
#[cold]
#[inline(never)]
pub(super) fn affinity<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    caster: Seat,
    permanents: &Filter,
) -> u32 {
    let counted = (s.battlefield().iter().copied())
        .filter(|&slot| {
            s.controller(slot) == caster && permanents.matches(s, t, slot, caster, &Words::NONE)
        })
        .collect();
    u32::try_from(s.count_objects(counted)).unwrap_or(u32::MAX)
}
