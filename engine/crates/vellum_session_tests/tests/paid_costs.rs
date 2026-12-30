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

#[test]
fn squad_count_and_exile_payment_are_public_only_on_commit() {
    use crate::play::Play;
    use vellum_cards::names::{ISLAND, MOUNTAIN, RUTHLESS_RADRAT, SWAMP};
    use vellum_engine::TurnStep;
    use vellum_engine::card::Purpose;
    use vellum_scenario::{P0, P1, Scenario};
    use vellum_session::Status;
    use vellum_session::prompt::{ButtonId, Click, ShapeBody};
    use vellum_session::protocol::{Candidate, GameEvent, Side, ZoneName};

    let board = Scenario::new("Choose eight cards to pay squad twice")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[RUTHLESS_RADRAT])
        .battlefield(P0, &[SWAMP; 3])
        .graveyard(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN,
            ],
        )
        .graveyard(P1, &[ISLAND])
        .library(P0, &[SWAMP; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::with(&board, None, StopsSetting::EXACT);
    let spell = play.named(RUTHLESS_RADRAT, ZoneName::Hand, Side::YOU)[0];
    let foreign = play.named(ISLAND, ZoneName::Graveyard, Side::OPPONENT)[0];
    let payment = play.named(SWAMP, ZoneName::Graveyard, Side::YOU);
    let cast = |play: &mut Play| {
        play.choose(|c| matches!(c, Candidate::Cast { .. }));
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::Squad));
        assert!(matches!(
            &prompt.body,
            ShapeBody::Number { values, value: 0, .. } if values == &[0, 1, 2]
        ));
        let before = play.prompt();
        assert_eq!(
            play.click(Click::Number { n: 3, on: None }).as_deref(),
            Some(before.as_str()),
        );
        play.click(Click::Number { n: 2, on: None });
        assert!(play.prompt().contains("Squad 2"));
        play.press(ButtonId::Confirm);
        assert!(play.decision().prompt.is(Purpose::ExileCost));
    };
    cast(&mut play);
    let before = play.prompt();
    assert_eq!(play.on(foreign).as_deref(), Some(before.as_str()));
    play.on(payment[0]);
    let opponent = play.game.opponent_view();
    assert!(!matches!(opponent.status, Status::Deciding { .. }));
    assert_eq!(opponent.players.at(Side::OPPONENT).graveyard.len(), 9);
    assert!(
        opponent
            .stack
            .iter()
            .all(|item| { matches!(item, StackItem::Spell { paid, .. } if paid.is_empty()) })
    );
    assert!(
        !opponent
            .events
            .iter()
            .any(|event| matches!(event, GameEvent::Cast { .. }))
    );

    assert!(
        play.decision()
            .prompt
            .buttons
            .iter()
            .any(|button| { button.id == ButtonId::Cancel && button.enabled })
    );
    play.view = play.game.cancel().unwrap();
    assert_eq!(play.object(spell).zone, ZoneName::Hand);
    assert_eq!(play.view.players.you().graveyard.len(), 9);
    assert!(play.view.stack.is_empty());

    cast(&mut play);
    for slot in payment {
        play.on(slot);
    }
    play.press(ButtonId::Confirm);
    assert_squad_is_public_and_resolves(&mut play);
}

/// Once the squad payment commits, both players see its count on the spell and on its trigger,
/// and then the two copies.
fn assert_squad_is_public_and_resolves(play: &mut crate::play::Play) {
    use vellum_session::protocol::{Candidate, GameEvent, ZoneName};

    let opponent = play.game.opponent_view();
    let count = |item: &StackItem| {
        matches!(
            item,
            StackItem::Spell { paid, .. } if paid == &[PaidCost::SquadWith { count: 2 }]
        )
    };
    for view in [&play.view, &opponent] {
        assert!(view.stack.iter().any(count), "{:?}", view.stack);
        assert!(
            view.events
                .iter()
                .any(|event| { matches!(event, GameEvent::Cast { item, .. } if count(item)) })
        );
        assert_eq!(
            view.objects
                .iter()
                .filter(|o| o.zone == ZoneName::Exile)
                .count(),
            8
        );
    }
    play.choose(|c| matches!(c, Candidate::Pass));
    let opponent = play.game.opponent_view();
    for view in [&play.view, &opponent] {
        assert!(view.stack.iter().any(|item| matches!(
            item,
            StackItem::Ability { triggered: true, text: Some(text), .. } if text == "Squad 2"
        )));
    }

    play.choose(|c| matches!(c, Candidate::Pass));
    let opponent = play.game.opponent_view();
    for view in [&play.view, &opponent] {
        assert!(
            view.events
                .iter()
                .any(|event| matches!(event, GameEvent::TokensCreated { count: 2, .. }))
        );
    }
}
