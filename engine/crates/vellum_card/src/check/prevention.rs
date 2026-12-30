//! "When damage is prevented this way" ([`Effect::PreventDamage`]'s `then`) and "for each color"
//! ([`Effect::ForEachColor`]): the shape each instruction needs.

use super::{Checked, Malformed};
use crate::ability::Behavior;
use crate::continuous::{Replaced, Replacement, Rewrite};
use crate::definition::{CardDef, Face};
use crate::effect::{
    Amount, Effect, Follow, Objects, Players, PreventSide, Prevention, Recipients,
};
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::prompt::Purpose;
use crate::trigger::TriggerEvent;
use crate::{ChosenKind, Filter};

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
                | Recipients::RandomOpponent
                | Recipients::TargetAndCreatures(_),
            ..
        } => Err(Malformed::NotYet(
            "excess damage dealt on to the controller of a player",
        )),
        _ => Ok(()),
    }
}

/// Whether `filter` asks only for a subtype or a color, or for the lack of it ("non-Human"), so
/// that it accepts the same sources whoever reads it.
const fn names_only_a_type(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Types(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Not(Filter::Types(_) | Filter::SubtypeWord(_) | Filter::ColorWords(_))
    )
}

/// A `then` names a reflexive ability of `face` and belongs to a shield on you that the next
/// damage uses up ([`Malformed::PreventionRider`]): the waiting ability is found by its card
/// and its controller, the player with the shield. Or it names a [`Replacement::IF_PREVENTED`]
/// and belongs to a shield on a target creature, about the combat damage it deals to players, or to
/// one of an amount on the first target of a spell that deals as much to its second, or on you and
/// your permanents, against any source or one of your choice, of a spell that deals as much to its
/// one target. Or it belongs to a shield about one target ([`about_a_target`]): on all or the next
/// of the damage it deals, for as much life, or on an amount it is dealt, for as many counters. A [`Prevention::AllFromSources`]
/// or [`Prevention::AllFromAnySource`] is about damage to you and the permanents of a filter, or a
/// [`Prevention::AllFromAnySource`] about damage to everything. The body of an [`Effect::ForEachColor`] is
/// a choice and the counters put on what was chosen ([`Malformed::ForEachColor`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two instructions have a shape to check"
)]
pub(super) const fn rider(scope: super::Scope<'_>, effect: &Effect) -> Checked {
    let face = scope.face;
    match effect {
        Effect::PreventDamage {
            prevention: Prevention::AllFrom(_) | Prevention::NextFrom(..) | Prevention::AllThen(_),
            ..
        } => all_from(effect),
        Effect::PreventDamage {
            to,
            prevention: Prevention::NextTime,
            then: None,
            ..
        } if to.are_everything() => next_to_anything(effect),
        Effect::PreventDamage {
            prevention: Prevention::NextTimeDealtBack,
            ..
        } => dealt_back(scope.ability, effect),
        Effect::PreventDamage {
            prevention: Prevention::AllFromOthersToYouAndYours,
            ..
        } => linked(scope, effect),
        Effect::PreventDamage {
            prevention: Prevention::AllFromSources | Prevention::AllFromAnySource,
            ..
        } => from_every_source(scope, effect),
        Effect::PreventDamage {
            prevention: Prevention::NextTimeFromSources,
            ..
        } => next_time_from(effect),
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
                return deals_on(scope, &face.abilities[then.index()], effect);
            }
            if then.index() < face.abilities.len()
                && about_a_target(scope.ability, effect, &face.abilities[then.index()])
            {
                return Ok(());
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
            if super::prevention_tokens::all_to_you_creates_tokens(face, effect)
                || yours
                    && (reflexive(face, *then)
                        || matches!(from, Some(Filter::Any))
                            && !*combat_only
                            && then.index() < face.abilities.len()
                            && gains_prevented_life(&face.abilities[then.index()]))
            {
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

/// [`Prevention::NextTimeDealtBack`] is an instruction of a spell, which deals the damage, and shields
/// its controller from any one source. The shield keeps no filter for the source to pass again.
const fn dealt_back(ability: &crate::Ability, effect: &Effect) -> Checked {
    if matches!(ability.kind(), crate::AbilityKind::Spell)
        && matches!(
            effect,
            Effect::PreventDamage {
                to: Recipients::Players(Players::You),
                prevention: Prevention::NextTimeDealtBack,
                from: Some(Filter::Any),
                side: PreventSide::To,
                combat_only: false,
                then: None,
            }
        )
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::NextTimeDealtBack` except on a spell that protects you from any one source",
        ))
    }
}

/// "The next time a red source of your choice would deal damage this turn, prevent that damage": one
/// shield against the chosen source, whatever it would damage. The shield outlasts its controller's
/// leaving the game, and its filter is read for whoever would be dealt the damage, so it must not say
/// "you".
const fn next_to_anything(effect: &Effect) -> Checked {
    if let Effect::PreventDamage {
        from: Some(from),
        side: PreventSide::To,
        combat_only: false,
        ..
    } = effect
        && (matches!(from, Filter::Any) || names_only_a_type(from))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "preventing the next damage to anything other than from a chosen source of given characteristics",
        ))
    }
}

/// [`Prevention::AllFrom`] prevents all damage from named objects, and [`Prevention::NextFrom`] some
/// of it, to permanents with no filter or
/// rider.
/// One with a rider of its own is checked by [`all_then`].
const fn all_from(effect: &Effect) -> Checked {
    if let Effect::PreventDamage {
        prevention: Prevention::AllThen(_),
        ..
    } = effect
    {
        return all_then(effect);
    }
    if matches!(
        effect,
        Effect::PreventDamage {
            to: Recipients::Permanents(_),
            prevention: Prevention::AllFrom(_) | Prevention::NextFrom(1.., _),
            from: None,
            side: PreventSide::To,
            combat_only: false,
            then: None,
        }
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::AllFrom` or `Prevention::NextFrom` but of damage to permanents, with no `from` filter or rider",
        ))
    }
}

/// [`Prevention::AllThen`] puts counters on the one target it shields, or gives you life for the
/// damage that permanents of a filter would deal. Its shield keeps no source and no other rider.
const fn all_then(effect: &Effect) -> Checked {
    if matches!(
        effect,
        Effect::PreventDamage {
            to: Recipients::Permanents(Objects::Target(_)),
            prevention: Prevention::AllThen(Follow::Counters(_) | Follow::CountersOfDamage(_)),
            from: None,
            side: PreventSide::To,
            then: None,
            ..
        } | Effect::PreventDamage {
            to: Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                ..
            }),
            prevention: Prevention::AllThen(Follow::GainLife),
            from: None,
            side: PreventSide::By,
            then: None,
            ..
        }
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::AllThen` but for counters on the target it shields, or life for the damage that the permanents of a filter would deal",
        ))
    }
}

/// [`Prevention::AllFromSources`] and [`Prevention::AllFromAnySource`] shield you and the
/// permanents of a filter, or everything, with a `from` filter that needs no resolution. The
/// latter may also shield a target from sources of a color or type, or of the color of your choice.
const fn all_from_sources(effect: &Effect) -> Checked {
    let Effect::PreventDamage {
        to,
        prevention,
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
    // cast the spell, so its filter may only read what the source is. A color of your choice is
    // kept with the shield.
    if to_them
        && matches!(
            effect,
            Effect::PreventDamage {
                to: Recipients::Permanents(Objects::Target(_))
                    | Recipients::Both(Players::Target(_), Objects::Target(_)),
                prevention: Prevention::AllFromAnySource,
                from: Some(
                    Filter::Colorless
                        | Filter::Colored
                        | Filter::ColorWords(_)
                        | Filter::Types(_)
                        | Filter::Chosen(ChosenKind::Color)
                ),
                ..
            }
        )
    {
        return Ok(());
    }
    // "Prevent all damage that sources of the color of your choice would deal this turn": one shield
    // for everything, which keeps the color.
    if to_them
        && to.are_everything()
        && matches!(
            effect,
            Effect::PreventDamage {
                prevention: Prevention::AllFromAnySource,
                from: Some(Filter::Chosen(ChosenKind::Color)),
                combat_only: false,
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
    // "Prevent all damage that would be dealt this turn by non-Human sources": a shield on each
    // player and one on each for the permanents they control, so that none ends as another player
    // leaves the game. The filter must not say "you", which each player's shield would read as that
    // player.
    let everyone = matches!(prevention, Prevention::AllFromAnySource)
        && to.are_everything()
        && matches!(to, Recipients::Both(_, Objects::InZoneOf { .. }))
        && matches!(from, Some(from) if names_only_a_type(from));
    // "Prevent all damage that creatures would deal to players this turn": a shield on each
    // player. As above, the filter must not say "you".
    let all_players = matches!(
        prevention,
        Prevention::AllFromSources | Prevention::AllFromAnySource
    ) && matches!(to, Recipients::Players(Players::EachPlayer))
        && matches!(from, Some(from) if names_only_a_type(from));
    match from {
        Some(from) if (yours || everyone || all_players) && to_them => {
            // Only a shield on a target, or one for everything, keeps what was chosen.
            if from.needs_a_resolution() || from.reads_chosen() {
                Err(Malformed::ShieldFilter)
            } else {
                Ok(())
            }
        }
        _ => Err(Malformed::NotYet(
            "`Prevention::AllFromSources` or `Prevention::AllFromAnySource` without a `from`, or for anything but damage to you and the permanents of a filter, or to everything from sources of given characteristics",
        )),
    }
}

/// Whether `ability` is written with [`crate::Replacement::IF_PREVENTED`] and only deals back what
/// was prevented ([`crate::KeywordEffect::ReflectPrevented`]), or is a reflexive trigger queued for
/// each prevented creature source.
pub(super) const fn reflects(ability: &crate::Ability) -> bool {
    (matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::Keyword(crate::KeywordEffect::ReflectPrevented))
    )) || (matches!(ability.kind(), crate::AbilityKind::Triggered)
        && matches!(
            ability.trigger(),
            Some(trigger) if matches!(trigger.event, crate::TriggerEvent::Reflexive)
        ))
}

/// A shield against every source a filter accepts, which deals back what it prevents ([`reflected`])
/// or has nothing follow.
const fn from_every_source(scope: super::Scope<'_>, effect: &Effect) -> Checked {
    if let Effect::PreventDamage {
        prevention: Prevention::AllFromAnySource,
        then: Some(then),
        ..
    } = effect
    {
        reflected(scope, effect, *then)
    } else {
        all_from_sources(effect)
    }
}

/// "Prevent all damage that would be dealt to you and planeswalkers you control this turn by sources
/// you don't control", whose rider `then` [`reflects`] it. The shield is one of a spell, which deals
/// the damage, and reads both filters as each source would deal its damage.
const fn reflected(scope: super::Scope<'_>, effect: &Effect, then: AbilityIx) -> Checked {
    let face = scope.face;
    if matches!(scope.ability.kind(), crate::AbilityKind::Spell)
        && then.index() < face.abilities.len()
        && reflects(&face.abilities[then.index()])
        && let Effect::PreventDamage {
            to:
                Recipients::Players(Players::You)
                | Recipients::Both(
                    Players::You,
                    Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    },
                ),
            from: Some(from),
            side: PreventSide::To,
            combat_only: false,
            ..
        } = effect
    {
        let bad_filter = if let Effect::PreventDamage {
            to:
                Recipients::Both(
                    Players::You,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                ),
            ..
        } = effect
        {
            filter.needs_a_resolution() || filter.reads_chosen()
        } else {
            false
        };
        if from.needs_a_resolution() || from.reads_chosen() || bad_filter {
            Err(Malformed::ShieldFilter)
        } else {
            Ok(())
        }
    } else {
        Err(Malformed::PreventionRider)
    }
}

/// [`Prevention::NextTimeFromSources`] shields you from permanents of given characteristics, or from
/// creatures of the type the source of the ability chose, which the shield keeps.
const fn next_time_from(effect: &Effect) -> Checked {
    if let Effect::PreventDamage {
        to: Recipients::Players(Players::You),
        from: Some(from),
        side: PreventSide::To,
        combat_only: false,
        then: None,
        ..
    } = effect
        && (from.is_creature_of_the_chosen_type() || names_only_a_type(from))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::NextTimeFromSources` except of damage to you by permanents of a type or creatures of the chosen type",
        ))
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

/// Whether `ability` is "you gain life equal to the damage prevented this way"
/// (`Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife { player: Players::You, amount: Amount::Carried })`).
pub(crate) const fn gains_prevented_life(ability: &crate::Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::GainLife {
            player: Players::You,
            amount: Amount::Carried,
        })
    )
}

/// Whether `ability` is "for each 1 damage prevented this way, put a [kind] counter on that
/// creature" ([`crate::effect::build::counters_for_prevented`]).
pub(crate) const fn puts_prevented_counters(ability: &crate::Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::AddCounters {
            objects: Objects::Carried,
            count: Amount::Carried,
            ..
        })
    )
}

/// Whether `effect`, a prevention of the spell or activated `ability`, shields or is against its one
/// target and `rider` follows it: "The next time target creature would deal damage this turn, prevent
/// that damage" or "prevent all damage target spell would deal this turn", and "you gain life equal
/// to the damage prevented this way". Or "prevent the next 3 damage that would be dealt to target
/// creature this turn", and "for each 1 damage prevented this way, put a +1/+1 counter on that
/// creature".
const fn about_a_target(ability: &crate::Ability, effect: &Effect, rider: &crate::Ability) -> bool {
    let Effect::PreventDamage {
        to: Recipients::Permanents(Objects::Target(target)),
        prevention,
        from: None,
        side,
        ..
    } = effect
    else {
        return false;
    };
    let [spec] = ability.targets() else {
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
                && puts_prevented_counters(rider)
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
const fn deals_to_target(ability: &crate::Ability, spec: usize) -> bool {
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

/// A card of several faces has at most one ability that [`deals_to_spells_target`]: a shield against
/// a chosen source finds it by its card alone ([`CardDef::deals_prevented`]).
pub(super) const fn card(card: &CardDef) -> Checked {
    let mut found = 0;
    let mut i = 0;
    while i < card.faces.len() {
        found += card.faces[i].deals_prevented();
        i += 1;
    }
    if card.faces.len() > 1 && found > 1 {
        Err(Malformed::NotYet(
            "a card of several faces with two abilities that deal the damage a shield prevents",
        ))
    } else {
        Ok(())
    }
}

/// The targets of the face's ability whose shield deals the damage: its spell ability, or an
/// activated ability whose prevention has a `then`. None without either.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only a prevention has a rider"
)]
pub(super) const fn spells_targets(face: &Face) -> &'static [crate::TargetSpec] {
    let mut i = 0;
    while i < face.abilities.len() {
        let ability = &face.abilities[i];
        let shields = match ability.kind() {
            crate::AbilityKind::Spell => true,
            crate::AbilityKind::Activated => matches!(
                ability.body(),
                Behavior::Data(Effect::PreventDamage { then: Some(_), .. })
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
const fn names_dealing(face: &Face, ability: AbilityIx) -> bool {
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
const fn deals_on(scope: super::Scope<'_>, rider: &crate::Ability, effect: &Effect) -> Checked {
    let ability = scope.ability;
    let shields_yours = matches!(
        effect,
        Effect::PreventDamage {
            to,
            prevention: Prevention::Next(_) | Prevention::NextAmount(_),
            from,
            side: PreventSide::To,
            combat_only: false,
            ..
        } if to.is_you_and_yours()
            && (from.is_none()
                || matches!(from, Some(Filter::Any)) && scope.face.deals_prevented() == 1)
            || matches!(to, Recipients::Players(Players::You)) && from.is_none()
    );
    if shields_yours && deals_to_target(rider, 0) && one_target(ability) {
        return Ok(());
    }
    let shields_the_first = matches!(
        effect,
        Effect::PreventDamage {
            to: Recipients::Permanents(Objects::Target(first)),
            prevention: Prevention::Next(_) | Prevention::NextAmount(_),
            from: None,
            side: PreventSide::To,
            ..
        } if first.index() == 0
            && !matches!(
                effect,
                Effect::PreventDamage {
                    prevention: Prevention::NextAmount(Amount::Divided { .. }),
                    ..
                }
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
const fn one_target(ability: &crate::Ability) -> bool {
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

/// Whether `effect` prevents the damage of "creatures other than target creature": the shield
/// keeps the target as it begins, so its filter never reads the target later.
pub(super) const fn keeps_its_target(effect: &crate::Effect) -> bool {
    matches!(
        effect,
        crate::Effect::PreventDamage {
            to: Recipients::Permanents(Objects::All {
                filter: crate::Filter::All(
                    [base, crate::Filter::Not(crate::Filter::OneOf(Objects::Target(_)))]
                ),
                ..
            }),
            side: crate::PreventSide::By,
            prevention: Prevention::All,
            from: None,
            then: None,
            ..
        } if !base.needs_a_resolution()
    )
}
