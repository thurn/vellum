//! The questions of optional effects say what a yes does.

use super::*;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::prelude::{Action, ME, P0, Resolve, TurnStep, advance_to};

/// The titles of the general optional questions `scenario` asks.
fn questions(scenario: &Scenario) -> Vec<String> {
    asked_in(std::slice::from_ref(scenario))
        .iter()
        .filter(|(decision, ..)| decision.prompt.is(Purpose::May))
        .map(|(decision, ..)| english(&decision.prompt.title))
        .collect()
}

#[test]
fn timebug_offers_to_remove_add_or_decline_in_one_choice() {
    use vellum_cards::props::Prop;
    use vellum_scenario::prelude::{CounterKind, DecisionKind, Permanent, Pick};
    use vellum_session::protocol::Candidate;

    const SCENARIO: Scenario = Scenario::new("Decline to change a time counter")
        .battlefield(P0, &[names::JHOIRAS_TIMEBUG])
        .permanents(
            P0,
            &[Permanent::new(Prop::Artifact).counters(CounterKind::Time, 2)],
        )
        .actions(&[
            ME.activates(names::JHOIRAS_TIMEBUG, 0),
            ME.targets(Prop::Artifact),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Done),
            ME.counters(Prop::Artifact, CounterKind::Time, 2),
        ]);
    let decision = decisions(&[SCENARIO])
        .into_iter()
        .find(|decision| decision.prompt.is(Purpose::OneOf))
        .expect("the optional instruction chooser");
    let candidates: Vec<_> = decision.candidates.iter().map(|c| &c.option).collect();
    assert_eq!(
        candidates,
        [
            &Candidate::Number { n: 0 },
            &Candidate::Number { n: 1 },
            &Candidate::Done
        ]
    );
    assert_eq!(english(&decision.prompt.words.confirm), "Decline");
}

#[test]
fn an_optional_counter_on_the_asking_permanent_names_the_counter() {
    const CROWD: Scenario = Scenario::new("Cheering Crowd asks for its counter")
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::CHEERING_CROWD])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[advance_to(1, TurnStep::PrecombatMain), Resolve, ME.yes()]);
    assert_eq!(questions(&CROWD), ["Put a +1/+1 counter on it?"]);
}

#[test]
fn an_optional_copy_of_the_cast_spell_says_so() {
    const VERSE: Scenario = Scenario::new("Spider-Verse asks to copy a flashed back spell")
        .battlefield(
            P0,
            &[
                names::SPIDER_VERSE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .graveyard(P0, &[names::STRIKE_IT_RICH])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::STRIKE_IT_RICH,
                face: FaceIx::FRONT,
                // Its flashback cost.
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
        ]);
    assert_eq!(questions(&VERSE), ["Copy that spell?"]);
}

#[test]
fn ripple_says_how_many_cards_a_yes_reveals() {
    const SURGE: Scenario = Scenario::new("Surging Sentinels asks to reveal four cards")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[names::SURGING_SENTINELS])
        .library(P0, &[names::PLAINS; 5])
        .actions(&[ME.casts(names::SURGING_SENTINELS), Resolve, ME.yes()]);
    assert_eq!(questions(&SURGE), ["Reveal the top four cards?"]);
}
