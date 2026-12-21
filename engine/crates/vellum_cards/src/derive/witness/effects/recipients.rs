//! Play the source with another legal recipient, or use what it granted after it resolves.

use vellum_card::{
    AbilityKind, CardDef, Duration, Effect, FaceIx, Filter, Node, Objects, Players, Subtype,
    TriggerEvent, Words,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0};

use super::has_effect;
use crate::derive::play::{Stimulus, direct_action, with_extra_stops};
use crate::derive::position::{Place, TURN, partners};
use crate::derive::recipe::Opening;
use crate::derive::witness::own;
use crate::props;

pub(in crate::derive) fn recipient_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    aura_activations(def, &mut out);
    combat_groups(def, &mut out);
    own::hand_choices(def, &mut out);
    play_exiled(def, &mut out);
    out
}

/// Cast an Aura before trying its own activated abilities and the ones it gives the
/// enchanted creature. An Aura put on the battlefield unattached goes to the graveyard
/// before anyone can activate it. The opponent has other creatures to target.
fn aura_activations(def: &'static CardDef, out: &mut Vec<Opening>) {
    let face = def.front();
    if !face.subtypes.read(&Words::NONE).contains(Subtype::Aura) {
        return;
    }
    let wearer = props::GREEN_CREATURE.card;
    for (granted, abilities) in [(false, face.abilities), (true, face.grants)] {
        for (i, ability) in abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated
                || !ability.zones().contains(Zone::Battlefield)
            {
                continue;
            }
            let index = u8::try_from(i).expect("a face has fewer than 256 abilities");
            let (who, action) = if granted {
                (
                    "enchanted creature",
                    Action::activate_granted(P0, wearer, index),
                )
            } else {
                ("Aura", Action::activate(P0, def.name, index))
            };
            let mut opening = Opening::new(
                def,
                Place::Hand,
                format!("activate {who} ability {i} after enchanting a creature"),
            );
            opening.permanent(P0, wearer);
            opening.cast(def, P0, def.name);
            opening.aim(P0, wearer);
            opening.stimuli.push(Stimulus::Try(action));
            out.push(opening);
        }
    }
}

/// With no combatants a spell that affects attackers can resolve without changing
/// anything. Keep an attacker distinct from the source, even for a creature type
/// that the ordinary combat openings lack. Check the effect before combat damage.
fn combat_groups(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some((place, action)) = direct_action(def, i) else {
            continue;
        };
        let mut combat = false;
        let mut subtype = None;
        let mut inspect = |filter: &Filter| {
            filter.walk(&mut |part| match part {
                Node::Filter(Filter::Attacking | Filter::Blocking | Filter::Blocked) => {
                    combat = true;
                }
                Node::Filter(f @ Filter::SubtypeWord(_)) => subtype = Some(*f),
                _ => {}
            });
        };
        ability.walk(&mut |node| {
            if let Node::Objects(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) = node
            {
                inspect(filter);
            }
        });
        let group = ability.targets().is_empty();
        for target in ability.targets() {
            inspect(&target.filter);
        }
        if !combat || (!group && subtype.is_none()) {
            continue;
        }
        let mut opening = Opening::new(def, place, format!("use ability {i} after blocks"));
        let attacker = subtype
            .and_then(|f| partners::candidate(def, f, &|_| false))
            .filter(|(_, permanent)| !permanent.token)
            .map_or(props::GREEN_CREATURE.card, |(_, permanent)| permanent.card);
        opening.admit(def, attacker);
        opening.permanent(P0, attacker);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
            Stimulus::Try(action),
        ]);
        let mut plays = vec![(opening.label, opening.stimuli)];
        with_extra_stops(def, &mut plays);
        out.extend(plays.into_iter().map(|(label, stimuli)| Opening {
            label,
            stimuli,
            start: opening.start,
            place,
        }));
    }
}

/// A permission has no visible effect until someone exercises it. Cast the
/// exiled card in the same turn, after combat for an attack trigger.
fn play_exiled(def: &'static CardDef, out: &mut Vec<Opening>) {
    for ability in def.front().abilities {
        if !has_effect(ability, &|e| {
            matches!(
                e,
                Effect::PermitCast {
                    player: Players::You,
                    cards: Objects::Those,
                    duration: Duration::EndOfTurn | Duration::UntilYourNextEndStep,
                    ..
                }
            )
        }) || !has_effect(ability, &|e| matches!(e, Effect::Exile(_)))
        {
            continue;
        }
        let mut opening = if ability.kind() == AbilityKind::Spell {
            let mut opening =
                Opening::new(def, Place::Hand, "cast a spell and play its exiled card");
            opening.cast(def, P0, def.name);
            opening
        } else if ability.trigger().is_some_and(|t| {
            matches!(
                t.event,
                TriggerEvent::Attacks
                    | TriggerEvent::AttacksWith(_)
                    | TriggerEvent::PlayerAttacks(_)
            )
        }) {
            let mut opening = Opening::new(
                def,
                Place::Battlefield(FaceIx::FRONT),
                "attack and play the exiled card",
            );
            if !def.front().types.contains(vellum_card::Types::CREATURE) {
                opening.permanent(P0, props::GREEN_CREATURE.card);
            }
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
            opening
        } else {
            continue;
        };
        // A free spell keeps this test independent of the mana spent on the source.
        let spell = props::COLORLESS_CREATURE.card;
        let setup = &mut opening.start.setup.players[P0.index()];
        setup.library = Vec::leak([&[spell], setup.library].concat());
        opening
            .stimuli
            .push(Stimulus::CastFrom(P0, spell, Zone::Exile));
        out.push(opening);
    }
}
