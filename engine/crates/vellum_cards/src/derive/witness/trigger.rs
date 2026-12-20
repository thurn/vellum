//! Positions where the player a trigger listens for changes whether it fires, plus gated
//! openings for trigger subjects, events, repetition, batches and turn-tally conditions.

use vellum_card::{Ability, CardDef, FaceIx, Players, TargetSpec, TriggerEvent, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::ME;

use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, preamble, start};
use crate::derive::recipe::Opening;
use crate::{names, props};

mod events;

fn attacks(ability: &Ability) -> bool {
    ability
        .trigger()
        .is_some_and(|t| !t.delayed && t.event == TriggerEvent::Attacks)
}

/// The usual tied life totals make every attack on a player an attack on a player with
/// the most life. Attack a player with less life, including with a token or a creature
/// that got the ability from a permanent entering this turn.
pub(in crate::derive) fn trigger_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    let front = def.front();
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face.abilities.iter().any(attacks) {
            continue;
        }
        let mut opening = attack(def, place, Permanent::new(props::GREEN_CREATURE.card));
        if let Some(index) = face
            .abilities
            .iter()
            .position(Ability::is_crew)
            .and_then(|i| u8::try_from(i).ok())
        {
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, face.name, index)));
        }
        out.push(opening);
    }
    // Aim backup at the creature that can attack now. Otherwise the generator can try
    // the attack first on the branch where the source gave itself the counter.
    if front.grants.iter().any(attacks)
        && front.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| t.is_this(TriggerEvent::Enters))
                && a.targets() == [TargetSpec::creature()]
        })
    {
        let mut opening = attack(def, Place::Hand, Permanent::new(props::GREEN_CREATURE.card));
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P0, def.name)),
            Stimulus::Act(ME.targets(props::GREEN_CREATURE.card)),
        ]);
        out.push(opening);
    }
    for token in def.tokens {
        if token.front().abilities.iter().any(attacks) {
            out.push(attack(def, Place::Hand, Permanent::token(token.name)));
        }
    }
    for opening in &mut out {
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::PostcombatMain));
    }
    // A removal spell from the opponent alone cannot tell "a spell" from "an opponent's
    // spell". Target our own permanent with a damage spell.
    if front
        .abilities
        .iter()
        .filter_map(Ability::trigger)
        .any(|t| t.event == TriggerEvent::BecomesTargetOfSpell && t.whose == Players::EachPlayer)
    {
        let place = Place::Battlefield(FaceIx::FRONT);
        let mut start = start(def, place, None);
        start.setup.players[P0.index()].hand = &[names::LIGHTNING_BOLT];
        start.interaction = Vec::leak([start.interaction, &[names::LIGHTNING_BOLT]].concat());
        let mut stimuli = preamble(def, place);
        stimuli.extend([
            Stimulus::Try(ME.casts(names::LIGHTNING_BOLT)),
            Stimulus::Aim(ME.targets(def.name)),
        ]);
        out.push(Opening {
            start,
            place,
            stimuli,
            label: "target your own permanent".to_owned(),
        });
    }
    out.extend(super::entry::evolve_openings(def));
    out.extend(events::subject_and_event_openings(def));
    out
}

/// The extra creature can crew or attack alongside the source. Seven cards in the
/// graveyard satisfy threshold and give a return trigger a cheap permanent to target.
fn attack(def: &'static CardDef, place: Place, attacker: Permanent) -> Opening {
    let mut start = start(def, place, None);
    start.setup.players[P1.index()].life = 17;
    let mine = &mut start.setup.players[P0.index()];
    mine.permanents = Vec::leak([mine.permanents, &[attacker]].concat());
    mine.graveyard = &[
        props::VANILLA.card,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
    ];
    Opening {
        place,
        start,
        stimuli: preamble(def, place),
        label: "attack a player with less life".to_owned(),
    }
}
