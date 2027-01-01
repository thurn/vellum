//! Whom a creature attacks ([`Recipients::AttackedBy`]), which only an instruction that deals one
//! amount of damage reads, in an ability with no targets that
//! triggers on that creature's attack or block.

use super::Malformed;
use crate::effect::{Amount, Effect, Objects, Recipients};
use crate::{Ability, Subject};
use crate::{CounterEffect, DamageInstruction};

/// What [`unread`] refuses.
const UNREAD: Malformed = Malformed::NotYet(
    "Recipients::AttackedBy outside Effect::DealDamage or DamageInstruction::DealDamageFrom of an ability with no targets that triggers on the attack or block of one creature, Objects::This or Objects::TriggeredOn",
);

/// Why the check refuses the recipients `effect` names, if nothing reads them there: a
/// [`Recipients::AttackedBy`], or a [`Recipients::PlayersWho`] ([`super::players_who::unread`]),
/// or a [`Recipients::TargetAndCreatures`] ([`super::target_and_creatures::unread`]), or a
/// [`Recipients::RandomOpponent`] ([`super::random_opponent::unread`]).
pub(super) const fn refused(effect: &Effect, ability: &Ability) -> Option<Malformed> {
    if super::players_who::unread(effect) {
        Some(Malformed::PlayersWho)
    } else if unread(effect, ability) {
        Some(UNREAD)
    } else if super::target_and_creatures::unread(effect) {
        Some(super::target_and_creatures::UNREAD)
    } else if super::random_opponent::unread(effect) {
        Some(super::random_opponent::UNREAD)
    } else {
        None
    }
}

/// Whether `effect`, an instruction of `ability`, names a [`Recipients::AttackedBy`] that nothing
/// reads.
const fn unread(effect: &Effect, ability: &Ability) -> bool {
    let pair = if let Effect::DealDamage {
        to: Recipients::AttackedBy(attacker),
        amount,
    } = effect
    {
        Some((attacker, amount))
    } else if let Effect::Damage(DamageInstruction::DealDamageFrom {
        to: Recipients::AttackedBy(attacker),
        amount,
        ..
    }) = effect
    {
        Some((attacker, amount))
    } else {
        None
    };
    if let Some((attacker, amount)) = pair {
        return !matches!(attacker, Objects::This | Objects::TriggeredOn)
            || matches!(amount, Amount::Divided { .. })
            // A planeswalker the trigger carries takes the place of the player its targets read.
            || !ability.targets().is_empty()
            || match ability.trigger() {
                Some(trigger) => {
                    !trigger.records_defending_player()
                        || matches!(attacker, Objects::This)
                            && !matches!(trigger.subject, Subject::This)
                }
                None => true,
            };
    }
    if let Effect::Damage(DamageInstruction::DealDamageSplit { parts, .. }) = effect {
        return in_parts(parts);
    }
    matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::AttackedBy(_),
            ..
        }) | Effect::Counters(CounterEffect::RemoveAllCountersFrom(
            Recipients::AttackedBy(_)
        ))
    )
}

const fn in_parts(parts: &[(Recipients, Amount)]) -> bool {
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i].0, Recipients::AttackedBy(_)) {
            return true;
        }
        i += 1;
    }
    false
}
