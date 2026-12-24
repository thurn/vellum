//! Openings for abilities that copy the spell they are on, as storm and demonstrate do. The
//! generator plays them after every other opening, so no scenario's number changes.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Effect, Governed, Objects, Subject, Subtype,
    TriggerEvent, TurnStep, Words, ZoneSet,
};
use vellum_scenario::{P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::has_effect;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::Opening;
use crate::{names, props};

pub(in crate::derive) fn copy_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    let front = def.front();
    let storm = front.abilities.iter().any(is_storm);
    if storm || front.abilities.iter().any(Ability::is_demonstrate) {
        cast_above(def, &mut out);
    }
    let aura = front.subtypes.read(&Words::NONE).contains(Subtype::Aura);
    let targets = front
        .abilities
        .iter()
        .any(|a| a.kind() == AbilityKind::Spell && !a.targets().is_empty());
    if storm && aura && targets {
        copy_onto_another_creature(def, &mut out);
    }
    if storm && front.abilities.iter().any(stops_a_block) {
        attack_past_two_blockers(def, &mut out);
    }
    out
}

fn is_storm(ability: &Ability) -> bool {
    ability.zones() == ZoneSet::STACK
        && ability
            .trigger()
            .is_some_and(|t| t.event == TriggerEvent::Casts && matches!(t.subject, Subject::This))
        && has_effect(ability, &|e| {
            matches!(
                e,
                Effect::CopySpell {
                    spells: Objects::This,
                    count: Amount::SpellsCastBefore,
                    ..
                }
            )
        })
}

/// Whether the ability is a spell's "target creature can't block this turn".
fn stops_a_block(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Spell
        && has_effect(ability, &|e| {
            e.starts()
                .is_some_and(|rule| matches!(rule.what, Governed::Block(Objects::Target(_))))
        })
}

/// "When you cast this spell" on the stack: cast another spell above it. A trigger on any spell
/// would trigger again, and resolve in place of the first spell.
fn cast_above(def: &'static CardDef, out: &mut Vec<Opening>) {
    let above = names::DARK_RITUAL;
    if def.name == above {
        return;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast an instant above the spell");
    opening.permanent(P0, props::GREEN_CREATURE.card);
    opening.permanent(P0, names::SWAMP);
    opening.hand(P0, above);
    opening.admit(def, above);
    opening.cast(def, P0, def.name);
    opening
        .stimuli
        .extend([Stimulus::TryRespond(P0, ME.casts(above)), Stimulus::Keep]);
    out.push(opening);
}

/// Storm on an Aura that enchants a creature you control: the copy needs a second one to choose
/// as its new target.
fn copy_onto_another_creature(def: &'static CardDef, out: &mut Vec<Opening>) {
    let first = props::GREEN_CREATURE.card;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "copy an Aura beside a second creature of your own",
    );
    opening.permanent(P0, first);
    opening.permanent(P0, props::GREEN_WHITE_CREATURE.card);
    opening.permanent(P0, names::ISLAND);
    opening.cast(def, P0, names::LEONIN_SCIMITAR);
    opening.cast(def, P0, def.name);
    opening.aim(P0, first);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Storm on "target creature can't block this turn": the spell and its copy stop one blocker
/// each. The final position shows nothing of that until a creature attacks and nobody is left to
/// block it.
fn attack_past_two_blockers(def: &'static CardDef, out: &mut Vec<Opening>) {
    let attacker = props::VANILLA.card;
    let blocker = props::GREEN_CREATURE.card;
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "storm past the only two blockers and attack",
    );
    opening.permanent(P0, attacker);
    opening.start.setup.players[P1.index()].permanents = const {
        &[
            Permanent::new(props::GREEN_CREATURE.card),
            Permanent::new(props::GREEN_WHITE_CREATURE.card),
        ]
    };
    opening.cast(def, P0, names::LEONIN_SCIMITAR);
    opening.cast(def, P0, def.name);
    opening.aim(P0, blocker);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::BeginningOfCombat),
        Stimulus::Act(ME.attacks_with(attacker)),
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    out.push(opening);
}
