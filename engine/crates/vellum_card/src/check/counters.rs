//! The counters an instruction puts: each kind a permanent enters with is said once, and a card
//! that puts a counter whose keyword is also a triggered ability lists that ability for layer 6
//! to grant ([`CounterKind::grants_ability`]).

use super::{Checked, Malformed, Scope};
use crate::counter::CounterKind;
use crate::definition::Face;
use crate::effect::{Effect, MOST_ARRIVAL_COUNTERS};
use crate::{CounterEffect, DamageInstruction};

/// The counters `effect`, an instruction of `face`, puts on permanents
/// ([`Malformed::DecayedCounter`], [`Malformed::ExaltedCounter`], [`Malformed::ArrivalCounters`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "every other instruction puts no counter or one whose keyword has no ability"
)]
pub(super) const fn placed_by(face: &Face, effect: &Effect) -> Checked {
    match effect {
        Effect::AddCounters { kind, .. }
        | Effect::Counters(
            CounterEffect::AddCountersUpTo { kind, .. }
            | CounterEffect::AddCountersBy { kind, .. }
            | CounterEffect::AddCountersToBoth { kind, .. }
            | CounterEffect::EntersWithAdditional { kind, .. }
            | CounterEffect::DistributeCounters { kind, .. }
            | CounterEffect::DistributeCountersBy { kind, .. },
        )
        | Effect::Choice(
            crate::ChoiceEffect::Counters(crate::CounterChoice::PutUpTo { kind, .. })
            | crate::ChoiceEffect::Joint(crate::JointChoice::CountersOnChosen { kind, .. }),
        )
        | Effect::ReturnTransformed {
            counters: Some((kind, _)),
            ..
        }
        | Effect::Damage(DamageInstruction::PreventDamage {
            prevention:
                crate::Prevention::AllThen(
                    crate::Follow::Counters(kind) | crate::Follow::CountersOfDamage(kind),
                ),
            ..
        })
        | Effect::CreateTokensWithCounters(crate::CounteredTokens { kind, .. }) => {
            return placed(face, *kind);
        }
        Effect::Counters(CounterEffect::AddRandomMissingCounter { kinds, .. }) => {
            return listed_kinds(face, kinds);
        }
        Effect::Counters(CounterEffect::AddCounterKinds { kinds, .. })
        | Effect::Choice(crate::ChoiceEffect::Counters(
            crate::CounterChoice::AddCountersOfChoice { options: kinds, .. },
        )) => {
            let mut i = 0;
            while i < kinds.len() {
                if let Err(malformed) = placed(face, kinds[i].0) {
                    return Err(malformed);
                }
                i += 1;
            }
            return Ok(());
        }
        _ => {}
    }
    let arriving = effect.arrival_counters();
    if let Effect::PutOntoBattlefield(put) | Effect::PutOntoAttached { put, .. } = effect
        && let Some(types) = put.counters_if
        && (arriving.is_empty() || types.is_empty())
    {
        return Err(Malformed::ArrivalCounters);
    }
    if let Effect::Bring(crate::Bring::ReturnCountedByType { put, only }) = effect
        && !counted_by_type(put, only)
    {
        return Err(Malformed::ArrivalCounters);
    }
    if let Effect::Bring(crate::Bring::ReturnCountedByFilter { put, only }) = effect
        && !counted_by_filter(put, only)
    {
        return Err(Malformed::ArrivalCounters);
    }
    if arriving.len() > MOST_ARRIVAL_COUNTERS {
        return Err(Malformed::ArrivalCounters);
    }
    let mut i = 0;
    while i < arriving.len() {
        let mut j = 0;
        while j < i {
            if arriving[j].0 as u16 == arriving[i].0 as u16 {
                return Err(Malformed::ArrivalCounters);
            }
            j += 1;
        }
        if let Err(malformed) = placed(face, arriving[i].0) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// Whether each kind of counter that [`crate::Bring::ReturnCountedByType`] limits to some types is
/// one that `put` gives, once, and `put` has no condition over all of its counters.
const fn counted_by_type(put: &crate::PutOnto, only: &[(CounterKind, crate::Types)]) -> bool {
    if only.is_empty() || put.counters_if.is_some() {
        return false;
    }
    let mut i = 0;
    while i < only.len() {
        let mut named = 0;
        let mut j = 0;
        while j < only.len() {
            named += (only[j].0 as u16 == only[i].0 as u16) as u8;
            j += 1;
        }
        if times_given(put, only[i].0) != 1 || named != 1 || only[i].1.is_empty() {
            return false;
        }
        i += 1;
    }
    true
}

/// [`counted_by_type`] for the filters of [`crate::Bring::ReturnCountedByFilter`], each of which
/// is some card types, one subtype or "its mana cost contains {X}".
const fn counted_by_filter(
    put: &crate::PutOnto,
    only: &[(CounterKind, &'static crate::Filter)],
) -> bool {
    if only.is_empty() || put.counters_if.is_some() {
        return false;
    }
    let mut i = 0;
    while i < only.len() {
        let mut named = 0;
        let mut j = 0;
        while j < only.len() {
            named += (only[j].0 as u16 == only[i].0 as u16) as u8;
            j += 1;
        }
        let (kind, filter) = only[i];
        let read = if let crate::Filter::Types(types) = filter {
            !types.is_empty()
        } else {
            matches!(
                filter,
                crate::Filter::SubtypeWord(_) | crate::Filter::ManaCostHasX
            )
        };
        if times_given(put, kind) != 1 || named != 1 || !read {
            return false;
        }
        i += 1;
    }
    true
}

/// How many times `put` lists `kind` among its counters.
const fn times_given(put: &crate::PutOnto, kind: CounterKind) -> u8 {
    let mut given = 0;
    let mut i = 0;
    while i < put.counters.len() {
        given += (put.counters[i].0 as u16 == kind as u16) as u8;
        i += 1;
    }
    given
}

impl Scope<'_> {
    /// Whether the ability can read the number of each counter `effect` has a permanent enter
    /// with.
    pub(super) const fn arrival_amounts(self, effect: &Effect) -> Checked {
        let arriving = effect.arrival_counters();
        let mut i = 0;
        while i < arriving.len() {
            if let Err(malformed) = self.amount(&arriving[i].1) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }
}

/// Whether an [`CounterEffect::AddCounterKinds`] names two or more kinds, each with a number above none
/// ([`Malformed::NoCounters`]).
pub(super) const fn kinds_said(kinds: &[(CounterKind, u8)]) -> Checked {
    if kinds.len() < 2 {
        return Err(Malformed::NoCounters);
    }
    let mut i = 0;
    while i < kinds.len() {
        if kinds[i].1 == 0 {
            return Err(Malformed::NoCounters);
        }
        i += 1;
    }
    Ok(())
}

/// A list of distinct counter kinds that this face can put on a permanent.
pub(super) const fn listed_kinds(face: &Face, kinds: &[CounterKind]) -> Checked {
    if kinds.is_empty() {
        return Err(Malformed::NoCounters);
    }
    let mut seen = [false; CounterKind::ALL.len()];
    let mut index = 0;
    while index < kinds.len() {
        let kind = kinds[index];
        if seen[kind as usize] {
            return Err(Malformed::NoCounters);
        }
        seen[kind as usize] = true;
        if let Err(malformed) = placed(face, kind) {
            return Err(malformed);
        }
        index += 1;
    }
    Ok(())
}

/// [`listed_kinds`] that are keyword counters (see CR 122.1b): each is given for its keyword.
pub(super) const fn keyword_kinds(face: &Face, kinds: &[CounterKind]) -> Checked {
    let mut index = 0;
    while index < kinds.len() {
        if kinds[index].keywords().is_empty() {
            return Err(Malformed::NoCounters);
        }
        index += 1;
    }
    listed_kinds(face, kinds)
}

/// Whether `face` grants the ability that a counter of `kind` gives, if it gives one.
const fn placed(face: &Face, kind: CounterKind) -> Checked {
    if !kind.grants_ability() {
        return Ok(());
    }
    let mut i = 0;
    while i < face.grants.len() {
        let ability = &face.grants[i];
        if matches!(kind, CounterKind::Decayed) && ability.says_decayed()
            || matches!(kind, CounterKind::Exalted) && ability.says_exalted()
        {
            return Ok(());
        }
        i += 1;
    }
    Err(if matches!(kind, CounterKind::Exalted) {
        Malformed::ExaltedCounter
    } else {
        Malformed::DecayedCounter
    })
}
