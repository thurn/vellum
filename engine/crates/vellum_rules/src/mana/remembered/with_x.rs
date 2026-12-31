//! Mana spent "only on costs that contain {X}" ([`AlsoPays::CostsWithX`]) or on costs that
//! contain `{C}` ([`AlsoPays::AbilitiesOrColorlessCost`]): which costs do.
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::mana::SymbolCount;
use vellum_card::{Ability, AlsoPays, KeyedGrants, ManaColor, ManaCost, ManaRestriction};
use vellum_kernel::UnsignedNumber;

use super::Paying;
use super::spells::may_pay_for;
use crate::card::{Castings, Face};
use crate::continuous::rule_change::Spelled;
use crate::layout::Layout;
use crate::state::{StackEntry, StackItem};
use crate::table::{Capability, GameTable};

/// The bit of [`Paying::symbols`] for a cost that has `{X}`.
const X: u8 = 1;
/// The bit of [`Paying::symbols`] for a cost that has `{C}`.
const COLORLESS: u8 = 1 << 1;

/// [`Paying::symbols`] of a payment of the mana cost of `face`.
#[inline]
pub(super) fn printed_symbols(t: &GameTable, face: &Face) -> u8 {
    let none = Castings::NONE;
    (u8::from(contains_x(t, face, none, false)) * X)
        | (u8::from(contains_colorless(t, face, none, false)) * COLORLESS)
}

/// Whether `cost` has a `{C}` mana symbol (see [CR 107.4c]). A symbol such as {C/W} is a colored
/// symbol of its own, not a `{C}` (see CR 107.4e).
///
/// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
#[inline]
pub(crate) fn has_colorless_symbol<N: UnsignedNumber, S: SymbolCount>(
    cost: &ManaCost<N, S>,
) -> bool {
    cost.symbols[ManaColor::Colorless.index()].into() > 0
}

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

/// Whether the total cost of casting `face` with the options `costs` has `{C}` in it: in its mana
/// cost, unless another cost is paid rather than that or it is cast `free` of it, or in an
/// additional or alternative cost it pays. Read only in a game with mana that asks.
#[inline]
fn contains_colorless(t: &GameTable, face: &Face, costs: Castings, free: bool) -> bool {
    t.can(Capability::RemembersMana)
        && (has_colorless_symbol(&face.cost) || !costs.is_empty())
        && spell_contains_colorless(t, face, costs, free)
}

#[cold]
#[inline(never)]
fn spell_contains_colorless(t: &GameTable, face: &Face, costs: Castings, free: bool) -> bool {
    t.restrictions()
        .iter()
        .any(|r| matches!(r.also, AlsoPays::AbilitiesOrColorlessCost(_)))
        && spell_has_colorless_cost(face, costs, t.keyed_grants(), free)
}

/// Whether the mana cost of casting `face` with `costs`, `free` of its mana cost or not, contains
/// a `{C}` symbol (see [CR 107.4c] and see [CR 601.2f]).
///
/// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
fn spell_has_colorless_cost(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
    free: bool,
) -> bool {
    if costs.is_empty() {
        return !free && has_colorless_symbol(&face.cost);
    }
    let mut has_alt = false;
    for o in costs.paid(face, grants) {
        if o.is_alternative() {
            has_alt = true;
        }
        if has_colorless_symbol(&o.cost()) {
            return true;
        }
    }
    !has_alt && !free && has_colorless_symbol(&face.cost)
}

/// Whether mana under `restriction` may pay for a spell cast as `face`, before the mana is known.
/// `contains_x` and `contains_colorless` say whether the spell's cost has `{X}` ([`contains_x()`])
/// or `{C}` ([`contains_colorless()`]).
pub(crate) fn may_pay(
    restriction: &ManaRestriction,
    face: &Face,
    spelled: Option<&Spelled>,
    contains_x: bool,
    contains_colorless: bool,
) -> bool {
    (contains_x && restriction.also == AlsoPays::CostsWithX)
        || (contains_colorless && matches!(restriction.also, AlsoPays::AbilitiesOrColorlessCost(_)))
        // Which card the mana names is asked of the payment ([`Paying::accepts`]).
        || restriction.also == AlsoPays::LastExiledWithThis
        || may_pay_for(restriction.cast, face, spelled)
}

/// Whether `paying`'s cost symbols (`{X}` or `{C}`) alone satisfy `restriction`.
#[inline]
pub(super) fn accepts_symbol_cost<L: Layout>(
    paying: &Paying<L>,
    restriction: &ManaRestriction,
) -> bool {
    (paying.symbols & X != 0 && restriction.also == AlsoPays::CostsWithX)
        || (paying.symbols & COLORLESS != 0
            && matches!(restriction.also, AlsoPays::AbilitiesOrColorlessCost(_)))
}

/// Whether an activated ability's cost has {X} in it.
fn ability_contains_x(ability: &Ability) -> bool {
    ability.cost().mana.x > 0
}

/// Whether an activated ability's cost has `{C}` in it.
fn ability_contains_colorless(ability: &Ability) -> bool {
    has_colorless_symbol(&ability.cost().mana)
}

impl<L: Layout> Paying<L> {
    /// The same payment, of a cost that has {X} in it if `contains_x`.
    #[inline]
    pub(crate) fn with_x(mut self, contains_x: bool) -> Self {
        self.symbols = (self.symbols & !X) | (u8::from(contains_x) * X);
        self
    }

    /// The same payment, of a cost that has `{C}` in it if `contains_colorless`.
    #[inline]
    pub(crate) fn with_colorless(mut self, contains_colorless: bool) -> Self {
        self.symbols = (self.symbols & !COLORLESS) | (u8::from(contains_colorless) * COLORLESS);
        self
    }

    /// The same payment, also marking `{C}` if `cost` has it, in a game whose cards make
    /// restricted mana: no other game reads the mark.
    #[inline]
    pub(crate) fn or_colorless<N: UnsignedNumber, S: SymbolCount>(
        mut self,
        t: &GameTable,
        cost: &ManaCost<N, S>,
    ) -> Self {
        self.set_colorless(t, cost);
        self
    }

    /// [`Paying::or_colorless`] in place, for the search's main path: a payment is large to copy.
    #[inline]
    pub(crate) fn set_colorless<N: UnsignedNumber, S: SymbolCount>(
        &mut self,
        t: &GameTable,
        cost: &ManaCost<N, S>,
    ) {
        if t.can(Capability::RemembersMana) {
            self.symbols |= u8::from(has_colorless_symbol(cost)) * COLORLESS;
        }
    }

    /// Whether restricted mana may pay any of it: a spell, an ability of a permanent some
    /// restriction accepts, a cost with `{X}` or `{C}`, or anything at all where some restriction
    /// lets its mana pay for everything but other spells ([`AlsoPays::Everything`]), in a game
    /// whose cards make such mana. One AND in any other game.
    #[inline]
    pub(crate) fn reads_restrictions(&self, t: &GameTable) -> bool {
        t.can(Capability::RemembersMana)
            && (self.spell.is_some()
                || self.abilities != 0
                || self.source.is_some()
                || self.symbols != 0
                || super::pays_everything(t))
    }

    /// The same payment, for casting `face` with the options `costs`, `free` of its mana cost
    /// or not ([`contains_x()`], [`contains_colorless()`]). [`Paying::casting`] alone is for the
    /// face's own mana cost.
    #[inline]
    pub(crate) fn for_costs(self, t: &GameTable, face: &Face, costs: Castings, free: bool) -> Self {
        if !t.can_either(Capability::RemembersMana, Capability::MarksMana) {
            return self;
        }
        Paying { costs, ..self }
            .with_x(contains_x(t, face, costs, free))
            .with_colorless(contains_colorless(t, face, costs, free))
            .limited_by(t, face, costs)
    }

    /// The same payment, for activating `ability`.
    #[inline]
    pub(super) fn for_ability(self, ability: &Ability) -> Self {
        self.with_x(ability_contains_x(ability))
            .with_colorless(ability_contains_colorless(ability))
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
