//! What the end of the game says of why the loser lost
//! ([CR 104.3](https://yawgatog.com/resources/magic-rules/#R1043)): "There are several ways to
//! lose the game." The card whose effect ended it, with the ability that did, or the source of
//! the damage that took the last life.

use crate::common::fixtures::{
    JACE_DRAWS_LIBRARY_EMPTY, JACE_MILLS_HIMSELF_EMPTY, JACES_OPPONENT_DRAWS_FROM_EMPTY_LIBRARY,
};
use vellum_cards::{CARDS, names};
use vellum_engine::event::{Event, Recipient};
use vellum_engine::{
    Choice, Observation, Opt, Outcome, Replay, Scratch, Seat, Step, TurnStep, apply, next,
};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{
    AbilityClass, AbilityRef, Culprit, LossReason, Moment, OutcomeView, Side, Status, player_view,
};

/// The end of `scenario` as `viewer` is told it: its actions that answer decisions are taken,
/// every other decision passed or answered with its first candidate, until the game ends.
fn ending(scenario: &Scenario, viewer: Seat) -> OutcomeView {
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap_or_else(|e| panic!("{e}"));
    let mut x = Scratch::recording();
    let scripted = scenario.actions.iter().filter(|a| {
        matches!(
            a,
            Action::Cast { .. } | Action::Activate { .. } | Action::Answer { .. }
        )
    });
    let mut actions = scripted.peekable();
    let outcome = loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => break o,
        };
        let c = match actions.peek() {
            Some(action) => match vellum_scenario::answer(&t, &s, &d, action) {
                Some(c) => {
                    actions.next();
                    c
                }
                None if d.len() == 1 => Choice(0),
                None => panic!(
                    "{action:?} doesn't answer {}",
                    vellum_scenario::describe(&t, &s, &d)
                ),
            },
            None => (0..d.len() as u16)
                .map(Choice)
                .find(|&c| d.candidates.option(c) == Some(Opt::Pass))
                .unwrap_or(Choice(0)),
        };
        apply(&mut s, &t, &mut x, &mut Replay, c);
    };
    let Outcome::Win(winner) = outcome else {
        panic!("no winner: {outcome:?}");
    };
    let loser = s.next_player(winner);
    let events = x.events.events();
    let cause = events.iter().find_map(|e| match *e {
        Event::Lose { player, cause } if player == loser => Some(cause),
        _ => None,
    });
    assert!(cause.is_some(), "the loss is an event");
    // As the session finds it: the last event that lowered the loser's life.
    let hurt_by = events.iter().rev().find_map(|e| match *e {
        Event::Damage {
            source,
            to: Recipient::Player(p),
            ..
        } if p == loser => Some(Some(source)),
        Event::LifeLoss { player, .. } if player == loser => Some(None),
        _ => None,
    });
    let view = player_view(
        &t,
        Observation::new(&s, viewer),
        Moment::Over {
            outcome,
            cause,
            hurt_by: hurt_by.flatten(),
        },
        StopsSetting::SMART,
        &[],
    );
    let Status::Over { outcome } = view.status else {
        panic!("the game is over");
    };
    outcome
}

fn by_jace(kind: AbilityClass, nth: u8) -> Culprit {
    Culprit {
        name: names::JACE_WIELDER_OF_MYSTERIES.to_owned(),
        ability: Some(AbilityRef { kind, nth }),
        text: None,
    }
}

#[test]
fn jaces_replacement_names_jace_and_his_first_paragraph() {
    let scenario = JACE_MILLS_HIMSELF_EMPTY;
    assert_eq!(
        ending(scenario, P1),
        OutcomeView::Win {
            winner: Side::OPPONENT,
            reason: LossReason::Effect,
            by: Some(by_jace(AbilityClass::Static, 0)),
            with: Vec::new()
        }
    );
}

#[test]
fn jaces_minus_eight_names_his_second_loyalty_ability() {
    let scenario = JACE_DRAWS_LIBRARY_EMPTY;
    assert_eq!(
        ending(scenario, P0),
        OutcomeView::Win {
            winner: Side::YOU,
            reason: LossReason::Effect,
            by: Some(by_jace(AbilityClass::Activated, 1)),
            with: Vec::new()
        }
    );
}

#[test]
fn drawing_from_an_empty_library_names_no_card() {
    let scenario = JACES_OPPONENT_DRAWS_FROM_EMPTY_LIBRARY;
    assert_eq!(
        ending(scenario, P1),
        OutcomeView::Win {
            winner: Side::OPPONENT,
            reason: LossReason::Library,
            by: None,
            with: Vec::new()
        }
    );
}

/// Mana Crypt's flip, lost on this seed as in its own scenarios, deals its controller their
/// last 3 life.
static CRYPT_TO_ZERO: Scenario = Scenario::new("Mana Crypt takes the last 3 life")
    .seed(2)
    .at(2, P1, TurnStep::PostcombatMain)
    .life(P0, 3)
    .permanents(P0, &[Permanent::new(names::MANA_CRYPT)])
    .library(P0, &[names::ISLAND]);

#[test]
fn zero_life_names_the_damage_source() {
    assert_eq!(
        ending(&CRYPT_TO_ZERO, P0),
        OutcomeView::Win {
            winner: Side::OPPONENT,
            reason: LossReason::Life,
            by: Some(Culprit {
                name: names::MANA_CRYPT.to_owned(),
                ability: None,
                text: None,
            }),
            with: Vec::new()
        }
    );
}

#[test]
fn combat_damage_to_zero_builds_the_final_view() {
    static COMBAT_TO_ZERO: Scenario = Scenario::new("combat damage takes the last 2 life")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .life(P1, 2)
        .permanents(P0, &[Permanent::new(names::GRIZZLY_BEARS)]);
    let (t, mut s) =
        vellum_scenario::position(&CARDS, &COMBAT_TO_ZERO).unwrap_or_else(|e| panic!("{e}"));
    let mut x = Scratch::recording();
    let outcome = loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => break o,
        };
        let c = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| {
                d.kind == vellum_engine::DecisionKind::Attacker
                    && d.candidates.option(c) != Some(Opt::Done)
            })
            .or_else(|| {
                (0..d.len() as u16)
                    .map(Choice)
                    .find(|&c| d.candidates.option(c) == Some(Opt::Pass))
            })
            .unwrap_or(Choice(0));
        apply(&mut s, &t, &mut x, &mut Replay, c);
    };
    assert_eq!(outcome, Outcome::Win(P0));
    let events = x.events.events();
    let cause = events.iter().find_map(|e| match *e {
        Event::Lose { player, cause } if player == P1 => Some(cause),
        _ => None,
    });
    let hurt_by = events.iter().rev().find_map(|e| match *e {
        Event::Damage {
            source,
            to: Recipient::Player(p),
            ..
        } if p == P1 => Some(source),
        _ => None,
    });
    // Building the finished game's view refreshes layers after lethal combat damage rather than
    // panicking on stale layers.
    let view = player_view(
        &t,
        Observation::new(&s, P0),
        Moment::Over {
            outcome,
            cause,
            hurt_by,
        },
        StopsSetting::SMART,
        &[],
    );
    assert!(matches!(view.status, Status::Over { .. }));
}

mod best_of_three {
    use super::*;
    use vellum_engine::Outcome::{Draw, Win};
    use vellum_protocol::match_play::{MatchId, MatchPhase};
    use vellum_session::{CandidateIndex, Game, MatchState, ReplayFile, SessionId, start_match};

    fn opening() -> MatchState {
        let mut start = start_match("dimir-hogaak", None, "greedy", u64::MAX).unwrap();
        start.humans = vec![P0, P1];
        start.agents.clear();
        MatchState::new(MatchId(7), SessionId(1), start).unwrap()
    }

    fn record(state: &MatchState, chooser: Seat) -> ReplayFile {
        let mut replay = ReplayFile::dealt(&state.opening);
        replay.seed = state.game_seed();
        replay.chooser = Some(chooser.get());
        replay
    }

    fn advance(state: &mut MatchState) {
        let game = state.game;
        let next = SessionId(game.0 + 2);
        assert_eq!(state.phase, MatchPhase::Sideboarding);
        state.submitted[0] = Some(state.committed[0].clone());
        assert!(!state.advance(game, next));
        state.submitted[1] = Some(state.committed[1].clone());
        assert!(!state.advance(game, game));
        assert!(state.advance(game, next));
        assert!(!state.advance(game, next));
        assert_eq!(state.phase, MatchPhase::Playing);
        assert_eq!(state.submitted, [None, None]);
    }

    fn play(outcomes: &[Outcome], expected: [u8; 2]) -> Vec<u64> {
        let mut state = opening();
        let mut chooser = P0;
        assert_eq!(state.next_chooser(), None);
        for (i, &outcome) in outcomes.iter().enumerate() {
            let game = state.game;
            assert_eq!(state.game_number as usize, i + 1);
            let replay = record(&state, chooser);
            assert!(state.score(game, Some(outcome), &replay));
            assert!(!state.score(game, Some(outcome), &replay));
            assert_eq!(state.results.len(), i + 1);
            assert_eq!(state.results[i].outcome, outcome);
            assert_eq!(state.results[i].chooser, chooser);
            assert_eq!(state.results[i].game, game);
            if i + 1 < outcomes.len() {
                chooser = match outcome {
                    Win(P0) => P1,
                    Win(P1) => P0,
                    Draw => chooser,
                    _ => unreachable!(),
                };
                assert_eq!(state.next_chooser(), Some(chooser));
                advance(&mut state);
                assert!(!state.score(game, Some(outcome), &record(&state, chooser)));
                assert!(!state.score(state.game, Some(outcome), &replay));
            }
        }
        assert_eq!(state.phase, MatchPhase::Finished);
        assert_eq!(state.next_chooser(), None);
        assert_eq!(state.wins, expected);
        assert_eq!(state.opening.seed, u64::MAX);
        assert!(!state.advance(state.game, SessionId(99)));
        state.results.iter().map(|result| result.seed).collect()
    }

    #[test]
    fn score_finishes_once_at_two_wins() {
        play(&[Win(P1), Win(P1)], [0, 2]);
        play(&[Win(P0), Win(P1), Win(P0)], [2, 1]);
    }

    #[test]
    fn score_draw_extends_match_with_repeatable_distinct_seeds() {
        let games = [Win(P0), Draw, Win(P1), Win(P0)];
        let seeds = play(&games, [2, 1]);
        assert_eq!(seeds, play(&games, [2, 1]));
        assert_eq!(seeds[0], u64::MAX);
        for (i, seed) in seeds.iter().enumerate() {
            assert!(!seeds[..i].contains(seed));
        }
    }

    #[test]
    fn score_draw_preserves_the_player_who_chose_to_go_second() {
        let mut state = opening();
        let mut game = Game::new(&CARDS, &state.opening, state.game).unwrap();
        while game.next_view().is_some() {}
        let id = game.open().unwrap().id();
        // PlayOrDraw offers Play, then Draw.
        game.choose(game.answer(id, CandidateIndex(1)).unwrap());
        let chooser = Seat::new(game.replay().chooser.unwrap());
        assert!(state.score(state.game, Some(Draw), game.replay()));
        assert_eq!(state.wins, [0, 0]);
        assert_eq!(state.next_chooser(), Some(chooser));
        advance(&mut state);
        let other = if chooser == P0 { P1 } else { P0 };
        assert!(!state.score(state.game, Some(Draw), &record(&state, other)));
        assert!(state.score(state.game, Some(Draw), &record(&state, chooser)));
        assert_eq!(state.next_chooser(), Some(chooser));
    }
}
