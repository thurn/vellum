//! What a spell on the stack says of the costs it was cast with, which its printed text does
//! not: an overloaded Damn destroys each creature, not its target
//! ([CR 702.96a](https://yawgatog.com/resources/magic-rules/#R70296a)): "If you chose to pay
//! this spell's overload cost, change its text by replacing all instances of the word 'target'
//! with the word 'each.'"

use crate::common::fixtures::{DAMN_NORMAL_CAST, DAMN_OVERLOADED};
use vellum_cards::CARDS;
use vellum_engine::{Observation, Seat};
use vellum_session::StopsSetting;
use vellum_session::protocol::{Moment, PaidCost, StackItem, player_view};

/// The costs each player sees on the stack at the scenario's decisions.
fn paid(scenario: &vellum_scenario::Scenario) -> Vec<Vec<PaidCost>> {
    let mut seen = Vec::new();
    vellum_scenario::visit(&CARDS, scenario, |t, s, _| {
        for viewer in [Seat::P0, Seat::P1] {
            let view = player_view(
                t,
                Observation::new(s, viewer),
                Moment::Thinking {
                    resolving: None,
                    decision: None,
                },
                StopsSetting::SMART,
                &[],
            );
            if let Some(StackItem::Spell { paid, .. }) = view.stack.last() {
                seen.push(paid.clone());
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    seen
}

#[test]
fn an_overloaded_spell_on_the_stack_says_so_to_both_players() {
    let seen = paid(DAMN_OVERLOADED);
    assert!(!seen.is_empty(), "Damn is seen on the stack");
    assert!(seen.iter().all(|p| p == &[PaidCost::Overload]), "{seen:?}");
}

#[test]
fn a_spell_cast_for_its_mana_cost_names_no_cost() {
    let seen = paid(DAMN_NORMAL_CAST);
    assert!(!seen.is_empty(), "Damn is seen on the stack");
    assert!(seen.iter().all(Vec::is_empty), "{seen:?}");
}

#[test]
fn a_dual_kicker_spell_shows_one_marker_with_the_paid_costs_to_both_players() {
    let scenarios = vellum_cards::library::casting::DUAL_KICKER;
    for (scenario, costs) in scenarios
        .iter()
        .zip([None, Some("{R}"), Some("{W}"), Some("{R} {W}")])
    {
        let seen = paid(scenario);
        let expected: Vec<_> = costs
            .map(|costs| PaidCost::KickerWith {
                costs: costs.to_owned(),
            })
            .into_iter()
            .collect();
        assert!(seen.len() >= 2, "both seats see the spell");
        assert!(
            seen.iter().all(|paid| *paid == expected),
            "expected {expected:?}, saw {seen:?}"
        );
    }
}

#[test]
fn affordable_kicker_choices_show_totals_and_cancel_returns_to_priority() {
    use crate::play::Play;
    use vellum_cards::names::{EYE_OF_UGIN, FOREST, ISLAND, STRIP_MINE, WASTESCAPE_BATTLEMAGE};
    use vellum_scenario::{P0, P1, Scenario};
    use vellum_session::prompt::ButtonId;
    use vellum_session::protocol::{Candidate, Side, ZoneName};

    let check = |lands: &'static [&'static str], expected: &[&str]| {
        let board = Scenario::new("Choose kicker")
            .at(3, P0, vellum_engine::TurnStep::PrecombatMain)
            .hand(P0, &[WASTESCAPE_BATTLEMAGE])
            .battlefield(P0, lands)
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6]);
        let mut play = Play::scenario(&board);
        let slot = play.named(WASTESCAPE_BATTLEMAGE, ZoneName::Hand, Side::YOU)[0];
        let before = play.prompt();
        play.on(slot).unwrap();
        let totals: Vec<_> = play
            .decision()
            .candidates
            .iter()
            .filter_map(|c| match &c.option {
                Candidate::Cast {
                    slot: card,
                    total_mana,
                    ..
                } if *card == slot => Some(total_mana.as_deref().expect("each way has a cost")),
                _ => None,
            })
            .collect();
        assert_eq!(totals, expected);
        assert_eq!(play.press(ButtonId::Decline), Some(before));
        assert_eq!(
            play.named(WASTESCAPE_BATTLEMAGE, ZoneName::Hand, Side::YOU),
            [slot]
        );
    };
    check(
        &[STRIP_MINE, STRIP_MINE, STRIP_MINE, FOREST, ISLAND],
        &["{1}{C}", "{1}{C}{G}", "{2}{C}{U}", "{2}{C}{G}{U}"],
    );
    check(&[STRIP_MINE, STRIP_MINE, FOREST], &["{1}{C}", "{1}{C}{G}"]);
    check(
        &[EYE_OF_UGIN, STRIP_MINE, FOREST, ISLAND],
        &["{C}", "{C}{G}", "{C}{U}", "{C}{G}{U}"],
    );
}

#[test]
fn a_replicated_spell_shows_the_paid_option_to_both_players() {
    let seen = paid(&vellum_cards::library::casting::REPLICATE[0]);
    assert!(
        seen.as_chunks::<2>()
            .0
            .iter()
            .any(|both| both.iter().all(|costs| costs == &[PaidCost::Replicate])),
        "neither view reported the paid replicate option: {seen:?}"
    );
}
