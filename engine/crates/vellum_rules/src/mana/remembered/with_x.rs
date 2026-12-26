//! Mana spent "only on costs that contain {X}" ([`AlsoPays::CostsWithX`]): which costs do.
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::{Ability, AlsoPays, ManaRestriction};

use super::Paying;
use super::spells::may_pay_for;
use crate::card::{Castings, Face};
use crate::continuous::rule_change::Spelled;
use crate::layout::Layout;
use crate::state::{StackEntry, StackItem};
use crate::table::{Capability, GameTable};

/// Whether the total cost of casting `face` with the options `costs` has {X} in it: in its mana
/// cost, unless another cost is paid rather than that or it is cast `free` of it, or in an
/// additional or alternative cost it pays. Read only in a game with mana that asks.
#[inline]
pub(crate) fn contains_x(t: &GameTable, face: &Face, costs: Castings, free: bool) -> bool {
    t.can(Capability::RemembersMana) && spell_contains_x(t, face, costs, free)
}

#[cold]
#[inline(never)]
fn spell_contains_x(t: &GameTable, face: &Face, costs: Castings, free: bool) -> bool {
    let mut restrictions = t.restrictions().iter();
    restrictions.any(|r| r.also == AlsoPays::CostsWithX)
        && crate::casting::x_range_start(face, costs, t.keyed_grants(), free).is_some()
}

/// Whether mana under `restriction` may pay for a spell cast as `face`, before the mana is known.
/// `contains_x` says whether the spell's cost has {X} ([`contains_x()`]).
pub(crate) fn may_pay(
    restriction: &ManaRestriction,
    face: &Face,
    spelled: Option<&Spelled>,
    contains_x: bool,
) -> bool {
    (contains_x && restriction.also == AlsoPays::CostsWithX)
        || may_pay_for(restriction.cast, face, spelled)
}

/// Whether an activated ability's cost has {X} in it.
fn ability_contains_x(ability: &Ability) -> bool {
    ability.cost().mana.x > 0
}

impl<L: Layout> Paying<L> {
    /// The same payment, of a cost that has {X} in it if `contains_x`.
    #[inline]
    pub(crate) fn with_x(self, contains_x: bool) -> Self {
        Paying { contains_x, ..self }
    }

    /// The same payment, for casting `face` with the options `costs`, `free` of its mana cost
    /// or not ([`contains_x()`]). [`Paying::casting`] alone is for the face's own mana cost.
    #[inline]
    pub(crate) fn for_costs(self, t: &GameTable, face: &Face, costs: Castings, free: bool) -> Self {
        if !t.can_either(Capability::RemembersMana, Capability::MarksMana) {
            return self;
        }
        Paying { costs, ..self }
            .with_x(contains_x(t, face, costs, free))
            .limited_by(t, face, costs)
    }

    /// The same payment, for activating `ability`.
    #[inline]
    pub(super) fn for_ability(self, ability: &Ability) -> Self {
        self.with_x(ability_contains_x(ability))
    }

    /// The same payment, for the spell or ability of `entry`: a spell cast `free` of its mana
    /// cost or not. The source of an ability may be gone by now.
    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    pub(crate) fn for_entry(self, t: &GameTable, entry: &StackEntry<L>, free: bool) -> Self {
        match entry.item {
            StackItem::Spell {
                card, face, costs, ..
            } => self.for_costs(t, t.def(card).face(face), costs, free),
            StackItem::Activated { .. } => match entry.ability_in(t) {
                Some(ability) => (self.for_ability(ability).reading(t, ability)).snowy(t, ability),
                None => self,
            },
            StackItem::Triggered { .. } => self,
        }
    }
}
