//! The openings that depend on what the card is: cast face down and turned up, and the events
//! its triggered abilities wait for on the battlefield.

use vellum_card::{Condition, Duration};
use vellum_engine::card::{Ability, AbilityKind, CardDef, Effect, FaceIx, TriggerEvent, Types};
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
                | TriggerEvent::AttacksWithAtLeast(..)
                | TriggerEvent::DealsDamage { .. }
                | TriggerEvent::IsDealtDamage { .. }
                | TriggerEvent::IsDealtDamageAtLeast(_)
                | TriggerEvent::GainsLife
                | TriggerEvent::GainsLifeFromSpell(_)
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

/// Where a copy of each opening stops, with the words its label gains. The oracles compare
/// only a scenario's final position, so a mutant (`crate::mutation`) whose difference is gone
/// by the time a run ends survives. Two kinds of copy end elsewhere:
///
/// - For a resolving `Effect::Modify` whose duration ends within the turn, which the mutation
///   check replaces with a longer one (`modify_neighbours`), the copy plays on past where the
///   card's own duration ends. For "until end of turn", that is the opponent's upkeep, past the
///   cleanup step ([CR 514.2]) and before "until your next turn" ends ([CR 611.2b]). For
///   "until end of combat", it is the second main phase.
/// - For a static ability that applies only as its permanent was cast a certain way
///   (`Condition::Paid`), as blitz's haste does, the copy stops once the stack is empty,
///   without following the delayed trigger that removes the permanent at the next end step
///   ([CR 702.152a]). Otherwise the static ability is gone from every final position.
///
/// The opening itself still ends where it did, so a change to what the effect does is still
/// seen there.
///
/// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
/// [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
fn extra_stops(def: &CardDef) -> Vec<(&'static str, Stimulus)> {
    stops_of(def, |_| true)
}

/// The stops of [`extra_stops`] that come from the abilities of `def` that `of` accepts.
fn stops_of(def: &CardDef, of: impl Fn(&Ability) -> bool) -> Vec<(&'static str, Stimulus)> {
    let stops = std::cell::RefCell::new(Vec::new());
    let add = |stop: (&'static str, Stimulus)| {
        let mut stops = stops.borrow_mut();
        if !stops.iter().any(|&(words, _)| words == stop.0) {
            stops.push(stop);
        }
    };
    let abilities = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants));
    if abilities.clone().any(|a| {
        a.layer()
            .is_some_and(|layer| matches!(layer.condition, Some(Condition::Paid(_))))
    }) {
        add(("and stop with the stack empty", Stimulus::Quiet));
    }
    for effect in abilities.filter(|&a| of(a)).flat_map(Ability::data_effects) {
        effect.any(&|e| {
            // "Until the end of your next turn": on into that turn, where an effect that ended
            // sooner is gone, and past its cleanup step, where this one has ended.
            if let Effect::Modify {
                duration: Duration::EndOfYourNextTurn,
                ..
            }
            | Effect::PermitCast {
                duration: Duration::EndOfYourNextTurn,
                ..
            }
            | Effect::PermitCastFreeFor {
                duration: Duration::EndOfYourNextTurn,
                ..
            } = e
            {
                add((
                    "and on to your next turn",
                    Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain),
                ));
                add((
                    "and on past your next turn",
                    Stimulus::PassUntil(TURN + 3, TurnStep::Upkeep),
                ));
            }
            if let Effect::Modify { duration, .. } = e {
                match duration {
                    Duration::EndOfTurn => add((
                        "and on to the next upkeep",
                        Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
                    )),
                    Duration::EndOfCombat => add((
                        "and on past combat",
                        Stimulus::PassUntil(TURN, TurnStep::PostcombatMain),
                    )),
                    _ => {}
                }
            }
            false
        });
    }
    stops.into_inner()
}

/// `openings` with a copy of each that ends at each of [`extra_stops`], unless it already plays
/// as far.
pub(in crate::derive) fn with_extra_stops(
    def: &CardDef,
    openings: &mut Vec<(String, Vec<Stimulus>)>,
) {
    let stops = extra_stops(def);
    for (label, stimuli) in openings.clone() {
        openings.extend(
            extended(&stops, &stimuli, false)
                .map(|(words, longer)| (format!("{label} {words}"), longer)),
        );
    }
}

/// `stimuli` once more for each of `stops` it does not already play as far as, with the words
/// its label gains.
fn extended<'a>(
    stops: &'a [(&'static str, Stimulus)],
    stimuli: &'a [Stimulus],
    advance_last_turn: bool,
) -> impl Iterator<Item = (&'static str, Vec<Stimulus>)> + 'a {
    let active_turn = if advance_last_turn {
        stimuli
            .iter()
            .filter_map(|s| match *s {
                Stimulus::PassUntil(t, step) if step != TurnStep::Upkeep => Some(t),
                _ => None,
            })
            .max()
            .unwrap_or(TURN)
    } else {
        TURN
    };
    stops.iter().filter_map(move |&(words, mut stop)| {
        if advance_last_turn
            && matches!(stop, Stimulus::PassUntil(t, TurnStep::Upkeep) if t == LAST_TURN)
            && active_turn == LAST_TURN
        {
            stop = Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep);
        }
        let reaches = match stop {
            Stimulus::PassUntil(turn, step) => stimuli
                .iter()
                .any(|s| matches!(*s, Stimulus::PassUntil(t, s) if (t, s) >= (turn, step))),
            _ => false,
        };
        (!reaches).then(|| (words, [stimuli, &[stop]].concat()))
    })
}

/// The stimuli of an opening built for an event, such as another artifact entering, played on
/// past where a temporary modification that a triggered ability of `def` makes ends, as
/// [`extra_stops`] plays the ordinary openings. The ordinary openings never make the event
/// happen, so without these a mutant whose effect lasts longer than the card's survives every
/// final position.
pub(in crate::derive) fn past_triggered_modifications(
    def: &CardDef,
    stimuli: &[Stimulus],
) -> Vec<(&'static str, Vec<Stimulus>)> {
    let stops = stops_of(def, |a| a.kind() == AbilityKind::Triggered);
    extended(&stops, stimuli, false).collect()
}

/// Like [`past_triggered_modifications`], for temporary modifications of any ability (including
/// activated and spell abilities in combat or gated effect openings) whose duration ends within
/// the turn.
pub(in crate::derive) fn past_temporary_modifications(
    def: &CardDef,
    stimuli: &[Stimulus],
) -> Vec<(&'static str, Vec<Stimulus>)> {
    let stops = stops_of(def, |_| true);
    extended(&stops, stimuli, false).collect()
}

/// Like [`past_temporary_modifications`], also advancing `Duration::EndOfTurn` stops on
/// opponent-turn (`LAST_TURN`) openings to `LAST_TURN + 1` upkeep. Used only on appended
/// `effect_openings` so earlier scenario numbers stay unchanged.
pub(in crate::derive) fn past_effect_modifications(
    def: &CardDef,
    stimuli: &[Stimulus],
) -> Vec<(&'static str, Vec<Stimulus>)> {
    let stops = stops_of(def, |_| true);
    extended(&stops, stimuli, true).collect()
}

/// Stop on each side of a turn change after the trigger source is in place.
/// For a beginning phase already past, the controller's next turn is two turns away.
pub(in crate::derive) fn step_stops(step: TurnStep) -> [Stimulus; 3] {
    let first = if step as u8 <= TurnStep::PrecombatMain as u8 {
        TURN + 2
    } else {
        TURN
    };
    [LAST_TURN, first, first + 2].map(|turn| Stimulus::PassUntil(turn, step))
}
