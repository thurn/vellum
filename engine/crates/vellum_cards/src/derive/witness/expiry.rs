//! Last openings for temporary modifications: each makes the ability's event happen in player
//! 0's own turn, or activates it in an upkeep, and then plays on past the cleanup step
//! ([CR 514.2]). There an effect that lasts "until end of turn" has ended and one that lasts
//! "until your next turn" or for good has not. The generator plays these after every other
//! opening of the card, so the numbers of the scenarios before them stay the same.
//!
//! [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142

use vellum_card::{
    Ability, AbilityKind, CardDef, Condition, Duration, Effect, Filter, Players, Subject,
    TriggerEvent, TurnPoint,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1};
use vellum_scenario_types::THEM;

use crate::derive::play::{Stimulus, past_effect_modifications};
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::{self, Opening, matches, source_name};
use crate::{CARDS, names};

pub(in crate::derive) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    // The event openings of these families stop as soon as the ability has resolved.
    if triggers_until_end_of_turn(def) {
        for opening in super::trigger_contrasts(def)
            .into_iter()
            .chain(super::sequence_openings(def))
            .chain(super::additional_trigger_openings(def))
        {
            for (words, stimuli) in past_effect_modifications(def, &opening.stimuli) {
                out.push(Opening {
                    label: format!("{} {words}", opening.label),
                    stimuli,
                    ..opening
                });
            }
        }
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if !lasts_until_end_of_turn(ability) {
                continue;
            }
            out.extend(activated_in_a_beginning_phase(def, place, i, ability));
            out.extend(opponent_casts_on_your_turn(def, place, ability));
        }
        out.extend(token_sacrificed_for_mana(def, place, ix, |filter| {
            matches!(filter, Filter::Token | Filter::Any)
        }));
    }
    out
}

fn lasts_until_end_of_turn(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|e| {
            matches!(
                e,
                Effect::Modify {
                    duration: Duration::EndOfTurn,
                    ..
                }
            )
        })
    })
}

fn triggers_until_end_of_turn(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(|a| a.kind() == AbilityKind::Triggered && lasts_until_end_of_turn(a))
}

/// "Activate only during your upkeep": the first such upkeep is in player 0's next turn, so the
/// effect has ended by the opponent's upkeep after it.
fn activated_in_a_beginning_phase(
    def: &'static CardDef,
    place: Place,
    i: usize,
    ability: &Ability,
) -> Option<Opening> {
    let Some(Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::Step(step),
    }) = ability.condition()
    else {
        return None;
    };
    if ability.kind() != AbilityKind::Activated || *step as u8 > TurnStep::PrecombatMain as u8 {
        return None;
    }
    let index = u8::try_from(i).ok()?;
    let mut opening = Opening::new(
        def,
        place,
        format!("activate ability {i} in your next {step:?} step and on to the next upkeep"),
    );
    // A creature each ability can target that survives until then, whatever it is given.
    if def.name != names::INDOMITABLE_ANCIENTS {
        opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
    }
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN + 2, *step),
        Stimulus::Try(Action::activate(P0, source_name(def, place), index)),
    ]);
    if !ability.targets().is_empty() {
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
    }
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN + 3, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// "Whenever an opponent casts a spell": the opponent casts Lightning Bolt at themselves in
/// player 0's turn. An effect of a spell they cast in their own turn, which player 0's next turn
/// follows, ends just as "until your next turn" does.
fn opponent_casts_on_your_turn(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
) -> Option<Opening> {
    let trigger = ability.trigger()?;
    let (Subject::A(filter) | Subject::Another(filter)) = trigger.subject else {
        return None;
    };
    if trigger.event != TriggerEvent::Casts
        || trigger.delayed
        || !matches!(trigger.whose, Players::EachOpponent | Players::EachPlayer)
        || def.name == names::LIGHTNING_BOLT
        || !matches(filter, CARDS.get(names::LIGHTNING_BOLT)?, P1, Zone::Stack)
    {
        return None;
    }
    let mut opening = Opening::new(
        def,
        place,
        "opponent casts an instant on your turn and on to the next upkeep",
    );
    opening.permanent(P1, names::MOUNTAIN);
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::BeginningOfCombat));
    opening.stimuli.push(Stimulus::PassPriorityTo(P1));
    opening.cast(def, P1, names::LIGHTNING_BOLT);
    opening
        .stimuli
        .push(Stimulus::Aim(THEM.targets_player(THEM)));
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    Some(opening)
}

/// [`token_sacrificed_for_mana`] for "Whenever you sacrifice a Treasure", played after every other
/// opening of the card.
pub(super) fn typed_token_sacrificed_for_mana(def: &'static CardDef) -> Vec<Opening> {
    let front = vellum_card::FaceIx::FRONT;
    token_sacrificed_for_mana(def, Place::Battlefield(front), front, |filter| {
        matches!(filter, Filter::SubtypeWord(_))
    })
}

/// "Whenever you sacrifice a token": the card makes a token that is sacrificed for mana, such as
/// a Treasure, and the token pays for a spell. One opening stops once the ability has resolved
/// and one after the turn has ended.
fn token_sacrificed_for_mana(
    def: &'static CardDef,
    place: Place,
    ix: vellum_card::FaceIx,
    wanted: impl Fn(Filter) -> bool,
) -> Vec<Opening> {
    let sacrifices = def.face(ix).abilities.iter().any(|a| {
        lasts_until_end_of_turn(a)
            && a.trigger().is_some_and(|t| {
                t.event == TriggerEvent::Sacrifices
                    && matches!(t.whose, Players::You | Players::EachPlayer)
                    && matches!(t.subject, Subject::A(filter) if wanted(filter))
            })
    });
    if !sacrifices || place != Place::Battlefield(vellum_card::FaceIx::FRONT) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for opening in recipe::product_openings(&CARDS, def) {
        let mut stimuli = opening.stimuli.clone();
        // The card's own openings stop with the spell on the stack. Its trigger is above it.
        while matches!(
            stimuli.last(),
            Some(Stimulus::Announce | Stimulus::Hold | Stimulus::Keep)
        ) {
            stimuli.pop();
        }
        for (words, stop) in [
            ("and resolve the trigger", Stimulus::Quiet),
            (
                "and on to the next upkeep",
                Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
            ),
        ] {
            let mut stimuli = stimuli.clone();
            stimuli.push(Stimulus::Keep);
            stimuli.push(stop);
            out.push(Opening {
                label: format!("{} {words}", opening.label),
                stimuli,
                ..opening
            });
        }
    }
    out
}
