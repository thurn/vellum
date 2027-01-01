//! Whether an object has a mana ability
//! ([`Filter::HasManaAbility`](vellum_card::Filter::HasManaAbility)), an activated ability
//! ([`Filter::HasActivatedAbility`](vellum_card::Filter::HasActivatedAbility)), one that is no
//! mana ability
//! ([`Filter::HasNonManaActivatedAbility`](vellum_card::Filter::HasNonManaActivatedAbility)), one
//! with {T} in its cost ([`Filter::HasTapAbility`](vellum_card::Filter::HasTapAbility)), or more
//! than one
//! ([`Condition::HasAnotherActivatedAbility`](vellum_card::Condition::HasAnotherActivatedAbility)).
//! Also whether its mana abilities could add {C}
//! ([`Filter::CouldProduceColorless`](vellum_card::Filter::CouldProduceColorless)).
//!
//! Implements: none. Tells the abilities of an object apart by their kind (see CR 602.1).

use std::sync::OnceLock;

use vellum_card::{
    Ability, AbilityKind, Amount, CostAction, Face, Kinds, ManaChange, ManaColor, Term, Words,
};

use crate::layout::{Large, Layout, PerLayout, Small};
use crate::state::State;
use crate::table::GameTable;

/// Whether `a` is an activated ability, a mana ability or not. A special action has the shape of
/// one and is none (see [CR 116.1]): "Special actions are actions a player may take when they
/// have priority that don't use the stack."
///
/// [CR 116.1]: https://yawgatog.com/resources/magic-rules/#R1161
fn is_activated(a: &Ability) -> bool {
    matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana) && !a.is_special_action()
}

/// Whether `a` is an activated ability and no mana ability (see CR 605.1a), nor a special action.
fn is_activated_beyond_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Activated && !a.is_special_action()
}

/// Whether `a` is an activated ability, a mana ability or not, with {T} in its cost (see CR 107.5).
/// Tapping another permanent as a cost is no {T}.
fn is_activated_with_tap(a: &Ability) -> bool {
    is_activated(a) && a.cost().does(CostAction::Tap)
}

/// Whether `a` is a mana ability: an activated one (see CR 605.1a) or a triggered one (see
/// CR 605.1b). A replacement effect that changes the mana a permanent produces is neither (see
/// CR 106.12b).
pub fn is_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        || matches!(
            a.changes_mana(),
            Some(
                ManaChange::Adds { .. }
                    | ManaChange::MayAddRestricted { .. }
                    | ManaChange::AddsChosenColor { .. }
                    | ManaChange::AddsWhenTappedForChosenColor { .. }
            )
        )
}

/// Whether `face` prints a mana ability, or has that of a basic land type (see CR 305.6).
pub fn prints_mana(face: &Face) -> bool {
    face.abilities.iter().any(is_mana) || crate::table::land_mana(face, &Words::NONE) != 0
}

/// Whether `face` prints an activated ability that isn't a mana ability.
pub fn prints_one_beyond_mana(face: &Face) -> bool {
    face.abilities.iter().any(is_activated_beyond_mana)
}

/// Whether `face` prints an activated ability with {T} in its cost, or has the mana ability of a
/// basic land type (see CR 305.6), whose cost is {T}.
pub fn prints_one_with_tap(face: &Face) -> bool {
    face.abilities.iter().any(is_activated_with_tap)
        || crate::table::land_mana(face, &Words::NONE) != 0
}

/// Whether a face prints a rampage ability ([`Ability::rampage_n`], see CR 702.23a).
pub fn prints_rampage(face: &Face) -> bool {
    face.abilities.iter().any(|a| a.rampage_n().is_some())
}

/// Whether `face` prints an activated ability, or has the mana ability of a basic land type (see
/// CR 305.6).
pub fn prints_one(face: &Face) -> bool {
    face.abilities.iter().any(is_activated) || crate::table::land_mana(face, &Words::NONE) != 0
}

/// The bit of {C} in a set of kinds of mana.
const COLORLESS: u8 = 1 << ManaColor::Colorless.index();

/// Tells which types of mana the permanent in a slot could produce, a bit each (see CR 106.7).
pub type ManaCouldProduce<L> = fn(&State<L>, &GameTable, <L as Layout>::Slot) -> u8;

/// The [`ManaCouldProduce`] of each layout, once the rules have installed it.
struct Evaluators;

impl PerLayout for Evaluators {
    type Of<L: Layout> = &'static OnceLock<ManaCouldProduce<L>>;
}

static IN_SMALL: OnceLock<ManaCouldProduce<Small>> = OnceLock::new();
static IN_LARGE: OnceLock<ManaCouldProduce<Large>> = OnceLock::new();

fn evaluator<L: Layout>() -> &'static OnceLock<ManaCouldProduce<L>> {
    L::of::<Evaluators>(&IN_SMALL, &IN_LARGE)
}

/// Gives the kernel the rules' evaluator of the mana a permanent could produce. That mana depends
/// on replacement effects and on amounts that only `vellum_rules` can evaluate, while every reader of
/// a [`Filter`](vellum_card::Filter), the search and the client among them, calls the kernel. The
/// rules install it whenever they advance a game, and every call passes the same function. It is
/// installed for each layout apart, so that the crate that compiles the rules for one layout need
/// not compile them for the other.
#[inline]
pub fn install_could_produce<L: Layout>(evaluate: ManaCouldProduce<L>) {
    evaluator::<L>().get_or_init(|| evaluate);
}

/// Whether `term` may add {C} itself. Every other kind of [`Kinds`] names colors, which {C} is
/// not, except [`Kinds::CouldProduce`], which reads other permanents.
fn adds_colorless(term: &Term) -> bool {
    term.amount != Amount::Fixed(0)
        && matches!(term.kinds, Kinds::Fixed(bits) if bits & COLORLESS != 0)
}

/// Whether `face` prints a mana ability that adds {C}, in some amount other than a printed 0.
pub fn prints_colorless_mana(face: &Face) -> bool {
    face.abilities
        .iter()
        .any(|a| a.kind() == AbilityKind::Mana && a.product().iter().any(adds_colorless))
}

impl<L: Layout> State<L> {
    /// Whether the permanent in `slot` could produce {C}
    /// ([`Filter::CouldProduceColorless`](vellum_card::Filter::CouldProduceColorless); see
    /// CR 106.7), as the rules evaluate it ([`install_could_produce`]).
    #[cold]
    #[inline(never)]
    pub fn could_produce_colorless(&self, t: &GameTable, slot: L::Slot) -> bool {
        let evaluate = evaluator::<L>().get();
        debug_assert!(
            evaluate.is_some(),
            "the rules install what a permanent could produce as they advance a game"
        );
        evaluate.is_some_and(|evaluate| evaluate(self, t, slot) & COLORLESS != 0)
    }

    /// Whether the object in `slot` has an activated ability now: a permanent after the layers,
    /// and a card elsewhere with what effects give it there.
    #[cold]
    #[inline(never)]
    pub(crate) fn has_activated_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.has_activated_ability_so_far(t, slot) || self.intrinsic_mana(t, slot) != 0
    }

    /// [`State::has_activated_ability`] of a card or spell whose characteristics are being worked
    /// out zone by zone: without the mana abilities that its land types would give it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_activated_ability_so_far(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot).any(|(_, a)| is_activated(a))
            || self.given_activations(t, slot).next().is_some()
    }

    /// The activated abilities among those effects give the card in `slot`. A card in exile may
    /// have been given a triggered one ([`vellum_card::KeywordEffect::GainInExile`]).
    fn given_activations<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = &'static Ability> + 's {
        (self.card_grants(t, slot))
            .map(|given| given.ability(t))
            .filter(|a| is_activated(a))
    }

    /// Whether the object in `slot` has an activated ability now that isn't a mana ability: a
    /// permanent after the layers, and a card elsewhere with what effects give it there, which is
    /// never a mana ability.
    #[cold]
    #[inline(never)]
    pub(super) fn has_non_mana_activated_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot)
            .any(|(_, a)| is_activated_beyond_mana(a))
            || self.given_activations(t, slot).next().is_some()
    }

    /// Whether the object in `slot` has an activated ability with {T} in its cost now: a permanent
    /// after the layers, and a card elsewhere with what effects give it there. That of a basic land
    /// type has one (see CR 305.6).
    #[cold]
    #[inline(never)]
    pub(super) fn has_tap_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.has_tap_ability_so_far(t, slot) || self.intrinsic_mana(t, slot) != 0
    }

    /// [`State::has_tap_ability`] of a card or spell whose characteristics are being worked out
    /// zone by zone: without the mana abilities that its land types would give it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_tap_ability_so_far(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot)
            .any(|(_, a)| is_activated_with_tap(a))
            || self.given_activations(t, slot).any(is_activated_with_tap)
    }

    /// Whether the object in `slot` has rampage now (see CR 702.23a), printed or given to it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_rampage(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot)
            .any(|(_, a)| a.rampage_n().is_some())
    }

    /// Whether the object in `slot` has a mana ability now: a permanent after the layers. What
    /// effects give a card elsewhere is never a mana ability.
    #[cold]
    #[inline(never)]
    pub fn has_mana_ability(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.has_mana_ability_so_far(t, slot) || self.intrinsic_mana(t, slot) != 0
    }

    /// [`State::has_mana_ability`] of a card or spell whose characteristics are being worked out
    /// zone by zone: without the mana abilities that its land types would give it.
    #[cold]
    #[inline(never)]
    pub(super) fn has_mana_ability_so_far(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.abilities(t, slot).any(|(_, a)| is_mana(a))
    }

    /// Whether the object in `slot` has two or more activated abilities now, so that each has
    /// another beside it: its own and those effects gave it, mana abilities and those of its
    /// basic land types among them (see CR 305.6).
    #[cold]
    #[inline(never)]
    pub fn has_several_activated_abilities(&self, t: &GameTable, slot: L::Slot) -> bool {
        let intrinsic = self.intrinsic_mana(t, slot).count_ones() as usize;
        let given = self.given_activations(t, slot).take(2).count();
        let written = self.abilities(t, slot).filter(|(_, a)| is_activated(a));
        intrinsic + given + written.take(2).count() >= 2
    }
}
