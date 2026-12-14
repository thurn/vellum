//! The openings that depend on what the card is: cast face down and turned up, and the events
//! its triggered abilities wait for on the battlefield.

use vellum_engine::card::{Ability, CardDef, FaceIx, TriggerEvent, Types};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0};

use super::{Stimulus, activations, is};
use crate::derive::position::{LAST_TURN, TURN};
use crate::props;

/// The openings of a card on the battlefield with face `f` up: its mana abilities, boasts and
/// reconfigures, and the events its triggers wait for.
pub(super) fn battlefield_openings(
    def: &'static CardDef,
    f: FaceIx,
) -> Vec<(String, Vec<Stimulus>)> {
    (activations::mana_taps(def, f).into_iter())
        .chain(activations::boasts(def, f))
        .chain(activations::during_step(def, f))
        .chain(activations::reconfigures(def, f))
        .chain(awaited(def, f))
        .collect()
}

/// The openings that cast `def` face down with `action` and then turn it face up once the spell
/// resolves, if the player can pay (CR 116.2b), which a "when this is turned face up" ability
/// waits for. A card that targets spells also gets one that turns it up in response to a
/// sorcery, so its trigger has a spell to target.
pub(super) fn face_up_openings(
    def: &CardDef,
    action: Action,
    label: &str,
    targets_spells: bool,
) -> Vec<(String, Vec<Stimulus>)> {
    let Action::Cast {
        player, card, face, ..
    } = action
    else {
        return Vec::new();
    };
    if !face.is_face_down() || !is(def, card) {
        return Vec::new();
    }
    let up = Action::TurnFaceUp { player, card };
    let mut out = vec![(
        format!("{label} and turn face up"),
        vec![Stimulus::Act(action), Stimulus::Try(up)],
    )];
    if targets_spells {
        let sorcery = Stimulus::Act(Action::cast(P0, props::SORCERY.card));
        out.push((
            format!("{label} and turn face up in response to a sorcery"),
            vec![Stimulus::Act(action), sorcery, Stimulus::Respond(up)],
        ));
    }
    out
}

/// The battlefield openings for events this face's triggered abilities wait for.
pub(super) fn awaited(def: &'static CardDef, f: FaceIx) -> Vec<(String, Vec<Stimulus>)> {
    let face = def.face(f);
    let mut events: Vec<TriggerEvent> = face
        .abilities
        .iter()
        .filter_map(Ability::trigger)
        .filter(|t| !t.delayed)
        .map(|t| t.event)
        .collect();
    events.dedup_by(|a, b| format!("{a:?}") == format!("{b:?}"));
    let mut out = Vec::new();
    let attacks = events.iter().any(|e| {
        matches!(
            e,
            TriggerEvent::Attacks
                | TriggerEvent::PlayerAttacks(_)
                | TriggerEvent::AttacksWith(_)
                | TriggerEvent::AttacksWithOther(_)
                | TriggerEvent::DealsDamage { .. }
                | TriggerEvent::IsDealtDamage { .. }
                | TriggerEvent::GainsLife
                | TriggerEvent::LosesLife
                | TriggerEvent::Dies
                | TriggerEvent::Leaves
        )
    });
    // An exert ability is chosen as its creature attacks (CR 701.43d). Its runs go on to its
    // controller's next upkeep, past the untap step an exerted creature skips.
    let exerts = face.abilities.iter().any(Ability::is_exert);
    let enlists = face.abilities.iter().any(Ability::is_enlist);
    if (attacks || exerts || enlists) && face.types.contains(Types::CREATURE) {
        let mut combat = vec![Stimulus::PassUntil(TURN, TurnStep::EndOfCombat)];
        if exerts {
            combat.push(Stimulus::PassUntil(TURN + 2, TurnStep::Upkeep));
        }
        out.push(("attack".to_owned(), combat));
    }
    for event in &events {
        match *event {
            TriggerEvent::Step(step) | TriggerEvent::FirstStep(step) => {
                for turn in [TURN, LAST_TURN] {
                    // The preamble plays this turn's beginning phase.
                    if turn > TURN || (step as u8) > TurnStep::PrecombatMain as u8 {
                        let until = Stimulus::PassUntil(turn, step);
                        out.push((format!("to {step:?} of turn {turn}"), vec![until]));
                    }
                }
            }
            TriggerEvent::Casts | TriggerEvent::CastsFrom(Zone::Hand) => {
                let cast = Stimulus::Act(Action::cast(P0, props::SORCERY.card));
                out.push(("cast a sorcery".to_owned(), vec![cast]));
            }
            _ => {}
        }
    }
    out
}
