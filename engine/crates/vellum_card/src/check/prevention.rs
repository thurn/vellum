//! "When damage is prevented this way" ([`Effect::PreventDamage`]'s `then`) and "for each color"
//! ([`Effect::ForEachColor`]): the shape each instruction needs.

use super::{Checked, Malformed};
use crate::Filter;
use crate::ability::Behavior;
use crate::continuous::{Replaced, Replacement, Rewrite};
use crate::definition::Face;
use crate::effect::{Amount, Effect, Objects, Players, PreventSide, Prevention, Recipients};
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::prompt::Purpose;
use crate::trigger::TriggerEvent;

/// Whether the engine deals the damage of `effect` as it says. Excess damage goes to the controller
/// of a permanent, so to no player's. Damage that can't be prevented is neither divided nor dealt to
/// what a creature attacks, which only [`Effect::DealDamage`] reads.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two instructions have a shape to check"
)]
pub(super) const fn damage(effect: &Effect) -> Checked {
    match effect {
        Effect::DealDamageUnpreventable {
            amount: Amount::Divided { .. },
            ..
        }
        | Effect::DealDamageUnpreventable {
            to: Recipients::AttackedBy(_),
            ..
        } => Err(Malformed::NotYet(
            "divided damage, or damage to what a creature attacks, that can't be prevented",
        )),
        Effect::DealDamageFromExcess {
            from: Objects::Target(_),
            to: Recipients::Permanents(Objects::Target(_)),
            amount: Amount::Power(Objects::Target(_)),
        } => Ok(()),
        Effect::DealDamageFromExcess { .. } => Err(Malformed::NotYet(
            "excess damage from a permanent needs a targeted source and recipient and a target's power",
        )),
        Effect::DealDamageExcess {
            to:
                Recipients::Players(_)
                | Recipients::Both(..)
                | Recipients::PlayersWho(..)
                | Recipients::AttackedBy(_)
                | Recipients::TargetAndCreatures(_),
            ..
        } => Err(Malformed::NotYet(
            "excess damage dealt on to the controller of a player",
        )),
        _ => Ok(()),
    }
}

/// A `then` names a reflexive ability of `face` and belongs to a shield on you that the next
/// damage uses up ([`Malformed::PreventionRider`]): the waiting ability is found by its card
/// and its controller, the player with the shield. Or it names a [`Replacement::IF_PREVENTED`]
/// and belongs to a shield on a target creature, about the combat damage it deals to players, or to
/// one of an amount on the first target of a spell that deals as much to its second. A [`Prevention::AllFromSources`]
/// or [`Prevention::AllFromAnySource`] is about damage to you and the permanents of a filter. The body of an [`Effect::ForEachColor`] is
/// a choice and the counters put on what was chosen ([`Malformed::ForEachColor`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two instructions have a shape to check"
)]
pub(super) const fn rider(scope: super::Scope<'_>, effect: &Effect) -> Checked {
    let face = scope.face;
    match effect {
        Effect::PreventDamage {
            prevention: Prevention::AllFrom(_),
            ..
        } => all_from(effect),
        Effect::PreventDamage {
            prevention: Prevention::AllFromOthersToYouAndYours,
            ..
        } => linked(scope, effect),
        Effect::PreventDamage {
            prevention: Prevention::AllFromSources | Prevention::AllFromAnySource,
            ..
        } => all_from_sources(effect),
        Effect::PreventDamage {
            to:
                Recipients::Permanents(Objects::InZoneOf { filter, .. })
                | Recipients::Both(_, Objects::InZoneOf { filter, .. }),
            prevention: Prevention::All,
            then: None,
            ..
        } => named_players_permanents(filter),
        Effect::PreventDamage {
            to,
            prevention,
            side,
            from,
            combat_only,
            then: Some(then),
        } => {
            // "If damage is prevented this way, [this] deals that much damage to any target".
            if names_dealing(face, *then) {
                return deals_on(scope.ability, effect);
            }
            // "If damage is prevented this way" of a creature that would deal it to players.
            if matches!(side, PreventSide::ByToPlayers) {
                let by_a_target = matches!(to, Recipients::Permanents(Objects::Target(_)))
                    && matches!(prevention, Prevention::NextTimeThisCombat)
                    && *combat_only
                    && from.is_none();
                return if by_a_target && if_prevented(face, *then) {
                    Ok(())
                } else {
                    Err(Malformed::PreventionRider)
                };
            }
            let yours = matches!(to, Recipients::Players(Players::You))
                && matches!(prevention, Prevention::NextTime)
                && matches!(side, PreventSide::To);
            if yours && reflexive(face, *then) {
                Ok(())
            } else {
                Err(Malformed::PreventionRider)
            }
        }
        Effect::ForEachColor(Effect::Sequence(
            [
                Effect::Choose {
                    among: Objects::All { .. },
                    prompt,
                    optional: false,
                    hidden: false,
                    ..
                },
                Effect::AddCounters {
                    objects: Objects::Those,
                    count: Amount::Fixed(_),
                    ..
                },
            ],
        )) if matches!(prompt.purpose, Purpose::ChooseOfColor) => Ok(()),
        Effect::ForEachColor(_) => Err(Malformed::ForEachColor),
        _ => Ok(()),
    }
}

/// [`Prevention::AllFrom`] prevents all damage from named objects to permanents with no filter or
/// rider.
const fn all_from(effect: &Effect) -> Checked {
    if matches!(
        effect,
        Effect::PreventDamage {
            to: Recipients::Permanents(_),
            prevention: Prevention::AllFrom(_),
            from: None,
            side: PreventSide::To,
            combat_only: false,
            then: None,
        }
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::AllFrom` must prevent all damage to permanents with no `from` filter or rider",
        ))
    }
}

/// [`Prevention::AllFromSources`] and [`Prevention::AllFromAnySource`] shield you and the
/// permanents of a filter, with a `from` filter that needs no resolution. The latter may also
/// shield a target permanent from sources of a color or type.
const fn all_from_sources(effect: &Effect) -> Checked {
    let Effect::PreventDamage {
        to,
        from,
        side,
        then,
        ..
    } = effect
    else {
        return Ok(());
    };
    let to_them = matches!(side, PreventSide::To) && then.is_none();
    // "That creature ... by colorless sources": the shield is on the target and can't tell who
    // cast the spell, so its filter may only read what the source is.
    if to_them
        && matches!(
            effect,
            Effect::PreventDamage {
                to: Recipients::Permanents(Objects::Target(_)),
                prevention: Prevention::AllFromAnySource,
                from: Some(
                    Filter::Colorless | Filter::Colored | Filter::ColorWords(_) | Filter::Types(_)
                ),
                ..
            }
        )
    {
        return Ok(());
    }
    // Each shield is on you, whom its filters read as "you", and outlasts the resolution.
    let yours = matches!(
        to,
        Recipients::Players(Players::You)
            | Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                ..
            })
            | Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }
            )
    );
    match from {
        Some(from) if yours && to_them => {
            if from.needs_a_resolution() {
                Err(Malformed::ShieldFilter)
            } else {
                Ok(())
            }
        }
        _ => Err(Malformed::NotYet(
            "`Prevention::AllFromSources` or `Prevention::AllFromAnySource` without a `from`, or for anything but damage to you and the permanents of a filter",
        )),
    }
}

/// "By creatures target opponent controls": the shield is on the player named, so its `filter`
/// can't also read "you" as the controller of the spell.
const fn named_players_permanents(filter: &crate::Filter) -> Checked {
    if matches!(filter, crate::Filter::Types(_)) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "preventing all damage to or by a named player's permanents of more than a card type",
        ))
    }
}

/// Whether `ability` of `face` is written with [`crate::Replacement::IF_PREVENTED`] and an
/// effect that asks nothing: it is carried out as damage is dealt, where no question can wait.
const fn if_prevented(face: &Face, ability: AbilityIx) -> bool {
    ability.index() < face.abilities.len()
        && matches!(
            face.abilities[ability.index()].replacement(),
            Some(Replacement {
                replaces: Replaced::None,
                rewrite: Rewrite::Also,
            })
        )
        && matches!(face.abilities[ability.index()].body(), Behavior::Data(effect) if !effect.asks())
}

/// Whether `ability` is "if damage is prevented this way, [this] deals that much damage to any
/// target": what a shield of the face's spell does for the second target of that spell
/// ([`crate::effect::build::deals_prevented_damage`]).
pub(super) const fn deals_to_second_target(ability: &crate::Ability) -> bool {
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
        }) if player.index() == 1 && permanent.index() == 1
    )
}

/// The targets of the face's spell ability, or none.
pub(super) const fn spells_targets(face: &Face) -> &'static [crate::TargetSpec] {
    let mut i = 0;
    while i < face.abilities.len() {
        if matches!(face.abilities[i].kind(), crate::AbilityKind::Spell) {
            return face.abilities[i].targets();
        }
        i += 1;
    }
    &[]
}

/// Whether `ability` of `face` is one that [`deals_to_second_target`].
const fn names_dealing(face: &Face, ability: AbilityIx) -> bool {
    ability.index() < face.abilities.len()
        && deals_to_second_target(&face.abilities[ability.index()])
}

/// The checks of a prevention whose `then` [`deals_to_second_target`]: the spell `ability` shields
/// its first target from an amount of damage and has a second.
const fn deals_on(ability: &crate::Ability, effect: &Effect) -> Checked {
    let shields_the_first = matches!(
        effect,
        Effect::PreventDamage {
            to: Recipients::Permanents(Objects::Target(first)),
            prevention: Prevention::Next(_) | Prevention::NextAmount(_),
            from: None,
            side: PreventSide::To,
            ..
        } if first.index() == 0
    );
    if shields_the_first && two_targets(ability) {
        Ok(())
    } else {
        Err(Malformed::PreventionRider)
    }
}

/// Whether `ability` is a spell with two targets, one permanent and one player or permanent.
const fn two_targets(ability: &crate::Ability) -> bool {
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

/// Whether `ability` of `face` is written with [`crate::Trigger::REFLEXIVE`].
pub(super) const fn reflexive(face: &Face, ability: AbilityIx) -> bool {
    ability.index() < face.abilities.len()
        && matches!(
            face.abilities[ability.index()].trigger(),
            Some(t) if t.delayed && matches!(t.event, TriggerEvent::Reflexive)
        )
}

/// The only optional shield rider. The decision offers exactly the damage prevented
/// and the carried object is the spell's original target.
pub(super) const fn offers_damage(ability: &crate::Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::May {
            player: Players::You,
            effect: Effect::DealDamage {
                to: Recipients::Permanents(Objects::Carried),
                amount: Amount::Carried
            }
        })
    )
}

/// One spell, one creature target and one optional damage instruction on the same face.
const fn linked(scope: super::Scope<'_>, effect: &Effect) -> Checked {
    let face = scope.face;
    if matches!(effect,
        Effect::PreventDamage {
            prevention: Prevention::AllFromOthersToYouAndYours,
            to:
                Recipients::Both(
                    Players::You,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Whose(Players::You),
                    },
                ),
            from: Some(Filter::Not(Filter::Whose(Players::You))),
            side: PreventSide::To,
            combat_only: false,
            then: Some(index),
        } if matches!(scope.ability.kind(), crate::AbilityKind::Spell)
            && matches!(
                scope.ability.targets(),
                [crate::TargetSpec {
                    kind: crate::TargetKind::Permanent,
                    filter: Filter::Types(crate::Types::CREATURE),
                    count: 1,
                    optional: false,
                    ..
                }]
            )
            && index.index() < face.abilities.len()
            && offers_damage(&face.abilities[index.index()]))
    {
        Ok(())
    } else {
        Err(Malformed::PreventionRider)
    }
}
