//! The shields and the damage dealt back that name what a spell or an ability targets.

use super::super::{Checked, Malformed};
use super::{delays_prevented_damage, gains_prevented_life, puts_prevented_counters};
use crate::DamageInstruction;
use crate::Filter;
use crate::ability::Behavior;
use crate::continuous::{Replaced, Replacement, Rewrite};
use crate::definition::Face;
use crate::effect::{Amount, Effect, Objects, Players, PreventSide, Prevention, Recipients};
use crate::index::AbilityIx;

/// Whether `effect`, a prevention of the spell or activated `ability`, shields or is against its one
/// target and `rider` follows it: "The next time target creature would deal damage this turn, prevent
/// that damage" or "prevent all damage target spell would deal this turn", and "you gain life equal
/// to the damage prevented this way". Or "prevent the next 3 damage that would be dealt to target
/// creature this turn", and "for each 1 damage prevented this way, put a +1/+1 counter on that
/// creature".
pub(super) const fn about_a_target(
    ability: &crate::Ability,
    effect: &Effect,
    rider: &crate::Ability,
) -> bool {
    let Effect::Damage(DamageInstruction::PreventDamage {
        to,
        prevention,
        from: None,
        side,
        ..
    }) = effect
    else {
        return false;
    };
    let [spec] = ability.targets() else {
        return false;
    };
    // "To any target", a shield of an amount whose rider waits for the end step.
    if let Recipients::Both(Players::Target(player), Objects::Target(target)) = to {
        return player.index() == 0
            && target.index() == 0
            && spec.count == 1
            && matches!(side, PreventSide::To)
            && matches!(prevention, Prevention::Next(_))
            && delays_prevented_damage(rider);
    }
    let Recipients::Permanents(Objects::Target(target)) = to else {
        return false;
    };
    let one = target.index() == 0
        && spec.count == 1
        && matches!(
            ability.kind(),
            crate::AbilityKind::Spell | crate::AbilityKind::Activated
        );
    let permanent = matches!(spec.kind, crate::TargetKind::Permanent);
    one && match side {
        PreventSide::By => {
            (permanent || matches!(spec.kind, crate::TargetKind::Spell))
                && matches!(prevention, Prevention::All | Prevention::NextTime)
                && gains_prevented_life(rider)
        }
        PreventSide::To => {
            permanent
                && matches!(prevention, Prevention::Next(_) | Prevention::NextAmount(_))
                && !matches!(prevention, Prevention::NextAmount(Amount::Divided { .. }))
                && (puts_prevented_counters(rider) || delays_prevented_damage(rider))
        }
        PreventSide::ToAndBy | PreventSide::ByToPlayers => false,
    }
}

/// Whether `ability` is "if damage is prevented this way, [this] deals that much damage to any
/// target": what a shield of the face's spell does for a target of that spell
/// ([`crate::effect::build::deals_prevented_damage`],
/// [`crate::effect::build::deals_prevented_damage_to_target`]).
pub(crate) const fn deals_to_spells_target(ability: &crate::Ability) -> bool {
    deals_to_target(ability, 0) || deals_to_target(ability, 1)
}

/// [`deals_to_spells_target`] of the target at the place `spec`.
pub(super) const fn deals_to_target(ability: &crate::Ability, spec: usize) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::DealDamage {
            to: Recipients::Both(Players::Target(player), Objects::Target(permanent)),
            amount: Amount::Carried,
        }) if player.index() == spec && permanent.index() == spec
    )
}

/// The targets of the face's ability whose shield deals the damage: its spell ability, or an
/// activated ability whose prevention has a `then`. None without either.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only a prevention has a rider"
)]
pub(in crate::check) const fn spells_targets(face: &Face) -> &'static [crate::TargetSpec] {
    let mut i = 0;
    while i < face.abilities.len() {
        let ability = &face.abilities[i];
        let shields = match ability.kind() {
            crate::AbilityKind::Spell => true,
            crate::AbilityKind::Activated => matches!(
                ability.body(),
                Behavior::Data(Effect::Damage(DamageInstruction::PreventDamage {
                    then: Some(_),
                    ..
                }))
            ),
            _ => false,
        };
        if shields {
            return ability.targets();
        }
        i += 1;
    }
    &[]
}

/// Whether `ability` of `face` is one that [`deals_to_spells_target`].
pub(super) const fn names_dealing(face: &Face, ability: AbilityIx) -> bool {
    ability.index() < face.abilities.len()
        && deals_to_spells_target(&face.abilities[ability.index()])
}

/// The checks of a prevention whose `then`, `rider`, [`deals_to_spells_target`]: the spell `ability`
/// shields its first target from an amount of damage and deals it to its second; or shields its
/// controller and their permanents and deals it to its only target; or the spell or activated
/// ability shields its controller alone and deals it to its only target. The shield of its controller
/// and their permanents may be against any one source of its controller's choice, which keeps neither
/// a filter for the source to pass again nor which ability deals the damage: the face has only one
/// that could.
pub(super) const fn deals_on(
    scope: crate::check::Scope<'_>,
    rider: &crate::Ability,
    effect: &Effect,
) -> Checked {
    let ability = scope.ability;
    let shields_yours = matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to,
            prevention: Prevention::Next(_) | Prevention::NextAmount(_),
            from,
            side: PreventSide::To,
            combat_only: false,
            ..
        }) if to.is_you_and_yours()
            && (from.is_none()
                || matches!(from, Some(Filter::Any)) && scope.face.deals_prevented() == 1)
            || matches!(to, Recipients::Players(Players::You)) && from.is_none()
    );
    if shields_yours && deals_to_target(rider, 0) && one_target(ability) {
        return Ok(());
    }
    let shields_the_first = matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Permanents(Objects::Target(first)),
            prevention: Prevention::Next(_) | Prevention::NextAmount(_),
            from: None,
            side: PreventSide::To,
            ..
        }) if first.index() == 0
            && !matches!(
                effect,
                Effect::Damage(DamageInstruction::PreventDamage {
                    prevention: Prevention::NextAmount(Amount::Divided { .. }),
                    ..
                })
            )
    );
    if shields_the_first && deals_to_target(rider, 1) && two_targets(ability) {
        Ok(())
    } else {
        Err(Malformed::PreventionRider)
    }
}

/// Whether `ability` is a spell or activated ability with one target, "any target" or "target
/// player or planeswalker".
pub(super) const fn one_target(ability: &crate::Ability) -> bool {
    matches!(
        ability.kind(),
        crate::AbilityKind::Spell | crate::AbilityKind::Activated
    ) && matches!(
        ability.targets(),
        [crate::TargetSpec {
            kind: crate::TargetKind::PermanentOrPlayer,
            count: 1,
            ..
        }]
    )
}

/// Whether `ability` is a spell with two targets, one permanent and one player or permanent.
pub(super) const fn two_targets(ability: &crate::Ability) -> bool {
    matches!(ability.kind(), crate::AbilityKind::Spell)
        && matches!(
            ability.targets(),
            [
                crate::TargetSpec {
                    kind: crate::TargetKind::Permanent,
                    count: 1,
                    ..
                },
                crate::TargetSpec {
                    kind: crate::TargetKind::PermanentOrPlayer,
                    count: 1,
                    ..
                },
            ]
        )
}
