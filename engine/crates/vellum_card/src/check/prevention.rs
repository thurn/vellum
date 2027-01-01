//! "When damage is prevented this way" ([`DamageInstruction::PreventDamage`]'s `then`) and "for each color"
//! ([`Effect::ForEachColor`]): the shape each instruction needs.

use crate::DamageInstruction;
mod dealt_back;
mod sources;
mod targets;

pub(crate) use targets::deals_to_spells_target;
pub(super) use targets::spells_targets;

use sources::{all_from_sources, of_spent_color};
use targets::{about_a_target, deals_on, names_dealing};

use super::{Checked, Malformed};
use crate::Filter;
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

/// Whether the engine deals the damage of `effect` as it says. Excess damage goes to the controller
/// of a permanent, so to no player's. Damage that can't be prevented is neither divided nor dealt to
/// what a creature attacks, which only [`Effect::DealDamage`] reads.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two instructions have a shape to check"
)]
pub(super) const fn damage(effect: &Effect) -> Checked {
    match effect {
        Effect::Damage(
            DamageInstruction::DealDamageUnpreventable {
                amount: Amount::Divided { .. },
                ..
            }
            | DamageInstruction::DealDamageUnstoppable {
                amount: Amount::Divided { .. },
                ..
            }
            | DamageInstruction::DealDamageUnpreventable {
                to: Recipients::AttackedBy(_),
                ..
            }
            | DamageInstruction::DealDamageUnstoppable {
                to: Recipients::AttackedBy(_),
                ..
            },
        ) => Err(Malformed::NotYet(
            "divided damage, or damage to what a creature attacks, that can't be prevented",
        )),
        Effect::Damage(DamageInstruction::DealDamageFromExcess {
            from: Objects::Target(_),
            to: Recipients::Permanents(Objects::Target(_)),
            amount: Amount::Power(Objects::Target(_)),
        }) => Ok(()),
        Effect::Damage(DamageInstruction::DealDamageFromExcess { .. }) => Err(Malformed::NotYet(
            "excess damage from a permanent needs a targeted source and recipient and a target's power",
        )),
        Effect::Damage(DamageInstruction::DealDamageExcess {
            to:
                Recipients::Players(_)
                | Recipients::Both(..)
                | Recipients::PlayersWho(..)
                | Recipients::AttackedBy(_)
                | Recipients::RandomOpponent
                | Recipients::TargetAndCreatures(_),
            ..
        }) => Err(Malformed::NotYet(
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
/// [`Prevention::AllFromAnySource`] about damage to everything.
/// The body of an [`Effect::ForEachColor`] has a shape of its own ([`for_each_color`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two instructions have a shape to check"
)]
pub(super) const fn rider(scope: super::Scope<'_>, effect: &Effect) -> Checked {
    let face = scope.face;
    match effect {
        Effect::Damage(DamageInstruction::PreventDamage {
            from: Some(Filter::SharesColorWithActivationMana),
            ..
        }) => of_spent_color(scope.ability, effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::AllFrom(_) | Prevention::NextFrom(..) | Prevention::AllThen(_),
            ..
        }) => all_from(effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::NextTimeThen(_),
            ..
        }) => next_time_to_yours(effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            to,
            prevention: Prevention::NextTime,
            then: None,
            ..
        }) if to.are_everything() => next_to_anything(effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::NextTimeDealtBack | Prevention::NextTimeDealtBackIf(_),
            ..
        }) => dealt_back::check(scope.ability, effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::AllFromOthersToYouAndYours,
            ..
        }) => linked(scope, effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::AllFromSources | Prevention::AllFromAnySource,
            ..
        }) => from_every_source(scope, effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            prevention: Prevention::NextTimeFromSources,
            ..
        }) => next_time_from(effect),
        Effect::Damage(DamageInstruction::PreventDamage {
            to:
                Recipients::Permanents(Objects::InZoneOf { filter, .. })
                | Recipients::Both(_, Objects::InZoneOf { filter, .. }),
            prevention: Prevention::All,
            then: None,
            ..
        }) => named_players_permanents(filter),
        Effect::Damage(DamageInstruction::PreventDamage {
            to,
            prevention,
            side,
            from,
            combat_only,
            then: Some(then),
        }) => {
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
                            && (gains_prevented_life(&face.abilities[then.index()])
                                || exiles_prevented_cards(&face.abilities[then.index()])))
            {
                Ok(())
            } else {
                Err(Malformed::PreventionRider)
            }
        }
        Effect::ForEachColor(body) => for_each_color(body),
        _ => Ok(()),
    }
}

/// The body of an [`Effect::ForEachColor`] is a choice and the counters put on what was chosen
/// ([`Malformed::ForEachColor`]).
const fn for_each_color(body: &Effect) -> Checked {
    if let Effect::Sequence(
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
    ) = body
        && matches!(prompt.purpose, Purpose::ChooseOfColor)
    {
        Ok(())
    } else {
        Err(Malformed::ForEachColor)
    }
}

/// "The next time a red source of your choice would deal damage this turn, prevent that damage": one
/// shield against the chosen source, whatever it would damage. The shield outlasts its controller's
/// leaving the game, and its filter is read for whoever would be dealt the damage, so it must not say
/// "you".
const fn next_to_anything(effect: &Effect) -> Checked {
    if let Effect::Damage(DamageInstruction::PreventDamage {
        from: Some(from),
        side: PreventSide::To,
        combat_only: false,
        ..
    }) = effect
        && (matches!(from, Filter::Any | Filter::OneOf(Objects::Those)) || names_only_a_type(from))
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
    if let Effect::Damage(DamageInstruction::PreventDamage {
        prevention: Prevention::AllThen(_),
        ..
    }) = effect
    {
        return all_then(effect);
    }
    if matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Permanents(_),
            prevention: Prevention::AllFrom(_) | Prevention::NextFrom(1.., _),
            from: None,
            side: PreventSide::To,
            combat_only: false,
            then: None,
        })
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::AllFrom` or `Prevention::NextFrom` but of damage to permanents, with no `from` filter or rider",
        ))
    }
}

/// [`Prevention::NextTimeThen`] gives you life for damage from a source of your choice to you and
/// permanents you control.
const fn next_time_to_yours(effect: &Effect) -> Checked {
    if matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }
            ),
            prevention: Prevention::NextTimeThen(Follow::GainLifeFromColors(_)),
            from: Some(Filter::Any),
            side: PreventSide::To,
            combat_only: false,
            then: None,
        })
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::NextTimeThen` but of damage from a chosen source to you and your permanents, for life",
        ))
    }
}

/// [`Prevention::AllThen`] puts counters on the one target it shields, or gives you life for the
/// damage that permanents of a filter would deal. Its shield keeps no source and no other rider.
const fn all_then(effect: &Effect) -> Checked {
    if matches!(
        effect,
        Effect::Damage(
            DamageInstruction::PreventDamage {
                to: Recipients::Players(Players::You),
                prevention: Prevention::AllThen(Follow::GainLifeFromColors(_)),
                from: Some(Filter::Any),
                side: PreventSide::To,
                then: None,
                ..
            } | DamageInstruction::PreventDamage {
                to: Recipients::Permanents(Objects::Target(_)),
                prevention: Prevention::AllThen(Follow::Counters(_) | Follow::CountersOfDamage(_)),
                from: None,
                side: PreventSide::To,
                then: None,
                ..
            } | DamageInstruction::PreventDamage {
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
        )
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "`Prevention::AllThen` but for counters on the target it shields, or life for the damage that the permanents of a filter would deal",
        ))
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
    if let Effect::Damage(DamageInstruction::PreventDamage {
        prevention: Prevention::AllFromAnySource,
        then: Some(then),
        ..
    }) = effect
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
        && let Effect::Damage(DamageInstruction::PreventDamage {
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
        }) = effect
    {
        let bad_filter = if let Effect::Damage(DamageInstruction::PreventDamage {
            to:
                Recipients::Both(
                    Players::You,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                ),
            ..
        }) = effect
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

/// [`Prevention::NextTimeFromSources`] shields you from permanents of given characteristics, from
/// creatures of the type the source of the ability chose, which the shield keeps, or from the
/// source of the ability itself.
const fn next_time_from(effect: &Effect) -> Checked {
    if let Effect::Damage(DamageInstruction::PreventDamage {
        to: Recipients::Players(Players::You),
        from: Some(from),
        side: PreventSide::To,
        combat_only: false,
        then: None,
        ..
    }) = effect
        && (from.is_creature_of_the_chosen_type()
            || names_only_a_type(from)
            || matches!(from, Filter::OneOf(Objects::This)))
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

/// Whether `ability` is "exile cards from the top of your library equal to the damage prevented this
/// way" ([`crate::effect::build::exile_prevented_from_library`]).
pub(crate) const fn exiles_prevented_cards(ability: &crate::Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::Exile(Objects::LibraryTop {
            players: Players::You,
            count: Amount::Carried,
        }))
    )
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

/// Whether `ability` is a shield's rider that leaves what it prevented to a delayed ability
/// ([`crate::effect::build::delay_prevented`]).
pub(crate) const fn delays_prevented_damage(ability: &crate::Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::Delay {
            carrying: Some(Amount::Carried),
            object: Some(Objects::Carried),
            player: None,
            ..
        })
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
        Effect::Damage(DamageInstruction::PreventDamage {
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
        }) if matches!(scope.ability.kind(), crate::AbilityKind::Spell)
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

/// Whether `effect` prevents the damage of "creatures other than target creature", or of the
/// creatures blocking or blocked by a target: the shield keeps the target as it begins, so its
/// filter never reads the target later.
pub(super) const fn keeps_its_target(effect: &crate::Effect) -> bool {
    matches!(
        effect,
        crate::Effect::Damage(crate::DamageInstruction::PreventDamage {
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
        }) if !base.needs_a_resolution()
    ) || matches!(
        effect,
        crate::Effect::Damage(crate::DamageInstruction::PreventDamage {
            to: Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: crate::Filter::InCombatWith(_, Objects::Target(_))
                    | crate::Filter::All([
                        crate::Filter::Types(crate::Types::CREATURE),
                        crate::Filter::InCombatWith(_, Objects::Target(_)),
                    ]),
            }),
            side: crate::PreventSide::By,
            prevention: Prevention::All,
            from: None,
            then: None,
            ..
        })
    )
}
