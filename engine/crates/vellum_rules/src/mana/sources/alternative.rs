//! A source's second way to make mana, by sacrificing itself, and the abilities the solver
//! reads to find one.
//!
//! Implements: none. Finds the mana abilities `mana::sources` forms twin classes of.

use crate::card::{AbilityKind, CostAction, ObjectAbility};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityMask as _, State};
use crate::table::{Capability, FaceFacts, GameTable, is_consumed};
use vellum_kernel::abilities::Abilities;

use super::super::remembered::restricted_beside_sacrifice;
use super::{allowed, can_tap, source};

/// A permanent's self-sacrificing mana ability beside its `{T}` mana ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::mana) struct SacrificeAlternative {
    pub(in crate::mana) kinds: u8,
    pub(in crate::mana) amount: u8,
    /// Whether the sacrifice ability also requires `{T}`. When true, tapping and sacrificing
    /// are mutually exclusive (twins); when false, a payment may tap the source first and
    /// sacrifice it afterwards.
    pub(in crate::mana) taps: bool,
}

/// The second way a source `player` controls makes mana, the permanent in `slot`,
/// which [`source`] found makes mana for {T} alone: its mana ability that sacrifices it
/// ([`is_consumed`]), as "{T}, Sacrifice this land: Add {U}{U}." beside
/// "{T}: Add {U}." or "Sacrifice this creature: Add {C}." beside a granted "{T}: Add one mana
/// of any color.". Each is a mana ability of its own, and its controller chooses which to
/// activate (see [CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a)): "A player
/// may activate an activated mana ability whenever they have priority". `alternatives` is
/// whether the game's cards have such a face ([`Capability::SacrificeAlternative`]): in a game
/// with none, nothing more is read.
#[inline]
pub(in crate::mana) fn sacrifice_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    alternatives: bool,
) -> Option<SacrificeAlternative> {
    if !alternatives {
        return None;
    }
    read_alternative(s, t, player, slot)
}

/// [`sacrifice_alternative`] in a game whose cards have such a face. Out of line.
#[cold]
#[inline(never)]
fn read_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<SacrificeAlternative> {
    find_alternative(s, t, player, slot).map(|(_, made, taps)| SacrificeAlternative {
        kinds: made.colors,
        amount: made.amount,
        taps,
    })
}

/// The ability of the permanent in `slot` that [`sacrifice_alternative`] activates.
pub(in crate::mana) fn alternative_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<ObjectAbility> {
    find_alternative(s, t, s.controller(slot), slot).map(|(ability, ..)| ability)
}

/// The first mana ability that sacrifices the permanent in `slot` and that `player` may
/// activate now, the mana it makes, and whether its cost also taps the permanent.
fn find_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<(ObjectAbility, crate::card::ManaSet, bool)> {
    if !may_be_sacrificed_for_mana(s, t, slot) {
        return None;
    }
    may_sacrifice_for_mana(s, t, slot)
        .find(|&(ability, a)| {
            is_consumed(a)
                && (!a.cost().does(CostAction::Tap) || can_tap(s, t, player, slot, s.derived(slot)))
                && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        })
        .map(|(ability, a)| (ability, a.produces(), a.cost().does(CostAction::Tap)))
}

/// Whether a continuous effect grants the permanent in `slot` a mana ability that sacrifices it, as
/// a mana creature that returned as a Treasure has: never, after one test, in a game with no such
/// ability beside another.
#[inline]
pub(in crate::mana) fn is_granted_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    t.can(Capability::SacrificeAlternative)
        && s.granted_abilities(t, slot).any(|(_, a)| is_consumed(a))
}

/// The abilities of the permanent in `slot` ([`State::abilities`]) that may include a mana
/// ability that sacrifices it ([`is_consumed`]), in their order ([`abilities_if`]).
#[inline]
pub(in crate::mana) fn may_sacrifice_for_mana<'s, L: Layout>(
    s: &'s State<L>,
    t: &'s GameTable,
    slot: L::Slot,
) -> Abilities<'s, L> {
    abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap)
}

/// The abilities of the permanent in `slot` ([`State::abilities`]) that may include one its
/// face has only where `face` says so of the face's facts, in their order: all of them where
/// it does or where its abilities may come from another face, and otherwise only those
/// granted or lent to it. The solver asks of every source it reads whether it has a mana
/// ability of a rare kind, such as one that sacrifices it, and in a game where one card has
/// one, most of the others' faces have none.
#[inline]
pub(in crate::mana) fn abilities_if<'s, L: Layout>(
    s: &'s State<L>,
    t: &'s GameTable,
    slot: L::Slot,
    face: impl FnOnce(FaceFacts) -> bool,
) -> Abilities<'s, L> {
    if face(s.definition(slot).facts(t)) || t.can(Capability::OtherFaceAbilities) {
        s.abilities(t, slot)
    } else {
        s.granted_abilities(t, slot)
    }
}

/// Whether [`abilities_if`] lists any ability: a scan of many permanents skips the others after a
/// test of the face's facts and one of what the permanent is granted, without building the list.
#[inline]
pub(in crate::mana) fn has_abilities_if<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: impl FnOnce(FaceFacts) -> bool,
) -> bool {
    face(s.definition(slot).facts(t))
        || t.can(Capability::OtherFaceAbilities)
        || (t.can(Capability::Grants) && !s.granted_to(slot).is_empty())
}

/// Whether the permanent in `slot` may have a mana ability that sacrifices it
/// ([`may_sacrifice_for_mana`]).
#[inline]
pub(in crate::mana) fn may_be_sacrificed_for_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    has_abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap)
}

/// Whether `ability` of the permanent in `slot` is the mana ability [`sacrifice_alternative`]
/// finds: one that sacrifices its source, which also makes mana for {T}
/// alone, which priority offers as an option of its own.
pub(crate) fn is_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    t.can(Capability::SacrificeAlternative)
        && s.abilities(t, slot).any(|(a, printed)| {
            a == ability && printed.kind() == AbilityKind::Mana && is_consumed(printed)
        })
        && source(s, t, s.controller(slot), slot, s.derived(slot))
            .is_some_and(|(.., consumed)| !consumed || restricted_beside_sacrifice(s, t, slot))
}
