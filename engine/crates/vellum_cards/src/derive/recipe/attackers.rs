//! Recipes for a spell or ability that targets an attacking or blocking creature.

use vellum_card::{Ability, AbilityKind, Behavior, DamageInstruction, Effect, Filter, Node, Seat};
use vellum_engine::{TurnStep, Zone};

use super::{CombatAction, Recipe};
use crate::derive::position::Place;

/// [`attacker_target_recipes`] of the spell ability `spell`.
pub(in crate::derive) fn attacker_targets(place: Place, spell: &Ability) -> Vec<Recipe> {
    attacker_target_recipes(place, spell, 0).collect()
}

/// Try a spell or activated ability that targets an attacker or a blocker during each
/// player's combat.
/// For a prevention shield, observe the game after combat damage has been dealt.
pub(super) fn attacker_target_recipes(
    place: Place,
    ability: &Ability,
    index: usize,
) -> impl Iterator<Item = Recipe> {
    let action = match (place, ability.kind()) {
        (Place::Hand, AbilityKind::Spell) => Some(CombatAction::Cast),
        (Place::Battlefield(_), AbilityKind::Activated)
            if ability.zones().contains(Zone::Battlefield) =>
        {
            u8::try_from(index).ok().map(CombatAction::Activate)
        }
        _ => None,
    };
    let through_damage = matches!(ability.body(), Behavior::Data(effect) if effect.any(
        &|instruction| matches!(instruction, Effect::Damage(DamageInstruction::PreventDamage { .. }))
    ));
    // A spell that moves a blocker can target any creature the defending player controls.
    // Try both sides of combat so the defender has creatures even when the caster has none.
    let mut blocking = matches!(ability.body(), Behavior::Data(effect) if effect.any(
        &|instruction| {
            matches!(
                instruction,
                Effect::Keyword(vellum_card::KeywordEffect::Combat(
                    vellum_card::CombatEffect::MayMoveBlocker { .. }
                ))
            )
        }
    ));
    let mut attacking = false;
    for target in ability.targets() {
        target.filter.walk(&mut |node| match node {
            Node::Filter(Filter::Attacking) => attacking = true,
            Node::Filter(Filter::Blocking | Filter::Blocked | Filter::InCombatWith(..)) => {
                blocking = true;
            }
            _ => {}
        });
    }
    let step = if blocking {
        TurnStep::DeclareBlockers
    } else {
        TurnStep::DeclareAttackers
    };
    action
        .filter(|_| attacking || blocking)
        .into_iter()
        .flat_map(move |action| {
            [Seat::P0, Seat::P1].map(|attacker| Recipe::TargetAttacker {
                attacker,
                action,
                step,
                through_damage,
            })
        })
}
