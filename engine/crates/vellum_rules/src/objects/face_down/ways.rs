//! Which of the ways to turn a face-down permanent face up a cost pays for, which some restricted
//! mana names: a morph cost, or the mana cost of a manifested creature. A game in which no mana
//! names one of them reads nothing of the permanent.
//!
//! Implements: none. Names what a cost pays for.
//! The parent module has the costs' rules, and `mana::remembered` compares what is paid with the
//! mana's restriction.

use vellum_card::{ActionSet, AlsoPays};

use crate::card::{CastingOption, Cost, FaceIx, ManaCost, Types};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The ways of turning the face-down permanent in `slot` face up that paying `cost` is, of those
/// that some mana names ([`ActionSet::MORPH_COST`], [`ActionSet::MANIFEST_MANA_COST`]). `cost` is
/// one that [`super::face_up_costs`] offers, whose X may have been added to its generic mana.
///
/// A manifested card whose mana cost equals its morph cost offers one cost, which is both. A
/// disguise cost is no morph cost, and a cloaked creature ([`FaceIx::DOWN_WARD`]) is no manifested
/// one, so paying for either is neither. [`ActionSet::NONE`] where no mana of the game names one.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
pub(super) fn paid_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    cost: &Cost,
) -> Result<ActionSet, Full> {
    let mut ways = ActionSet::NONE;
    let named = ActionSet::MORPH_COST.union(ActionSet::MANIFEST_MANA_COST);
    if !t
        .restrictions()
        .iter()
        .any(|r| matches!(r.also, AlsoPays::SpecialActions(actions) if actions.intersects(named)))
    {
        return Ok(ways);
    }
    let manifested = s.manifested(slot)
        && s.object(slot).face() == FaceIx::DOWN
        && s.types(t, slot).contains(Types::CREATURE);
    if manifested
        && let Some(card) = s.represented_def(t, slot)
        && pays(cost, &Cost::mana(card.front().cost))
    {
        ways = ways.union(ActionSet::MANIFEST_MANA_COST);
    }
    if let (Some(def), Some(permanent)) = (s.card_def(t, slot), s.permanent_at(slot)) {
        let front = def.front();
        let morph = front.casting.iter().any(|option| {
            let (CastingOption::Morph(printed) | CastingOption::Megamorph(printed)) = option else {
                return false;
            };
            let mut effective = *printed;
            effective.mana = crate::continuous::morph_cost::increase(
                s,
                t,
                s.controller(slot),
                effective.mana,
            );
            pays(cost, &effective)
        });
        // A creature that would have lost morph face up is turned up for an equal mana cost alone.
        if morph && super::keeps_face_up_abilities(s, t, permanent, front)? {
            ways = ways.union(ActionSet::MORPH_COST);
        }
    }
    Ok(ways)
}

/// Whether `paid` is the cost `printed`, with some value of its X, if it has one, added to its
/// generic mana.
fn pays(paid: &Cost, printed: &Cost) -> bool {
    let but_generic = |mana: ManaCost| ManaCost { generic: 0, ..mana };
    let added = paid.mana.generic.checked_sub(printed.mana.generic);
    paid.parts() == printed.parts()
        && but_generic(paid.mana) == but_generic(printed.mana)
        && match printed.mana.x {
            0 => added == Some(0),
            symbols => added.is_some_and(|added| added % symbols == 0),
        }
}
