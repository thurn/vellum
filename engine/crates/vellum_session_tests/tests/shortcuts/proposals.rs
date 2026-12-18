//! A shortcut's proposal: the other players' answers, which set the iteration they play
//! themselves, the alternatives and opponent the proposer chooses, and the offers each human
//! seat gets.

use vellum_card::{
    ObjectAbility, ShortcutAlternative, ShortcutAnswer, ShortcutDef, ShortcutOption,
    ShortcutOutcome, ShortcutPick, ShortcutStep,
};
use vellum_cards::names::{BRAINSTORM, HELIOD_SUN_CROWNED, ISLAND, KIKI_JIKI_MIRROR_BREAKER};
use vellum_cards::names::{PESTERMITE, WALKING_BALLISTA};
use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, Layout, Observation, Opt, Seat, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_search::{Agent, AgentDecision};
use vellum_session::protocol::{GameEvent, OutcomeView, ShortcutResponse, Side};
use vellum_session::replay::Entry;
use vellum_session::save::Responded;
use vellum_session::{CandidateIndex, Game, PlayerView, ReplayFile, SessionError, Status};

use super::{
    SESSION, acererak, ballista, decision, give_lifelink, main_priority, offer, offer_of,
    pass_once, prepared, proposal, propose, recorded, recorded_among, recorded_with,
    shortcut_entries, to_human_or,
};
use vellum_cards::names::ALUREN;
use vellum_cards::{CARDS, SHORTCUTS};

/// An opponent that passes at every priority, and otherwise takes each decision's first
/// candidate.
pub(super) struct Passes;

impl<L: Layout> Agent<L> for Passes {
    fn choose(&mut self, _: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        let pass = d.candidates.options().position(|o| o == Opt::Pass);
        Choice(u16::try_from(pass.unwrap_or(0)).unwrap())
    }
}

/// Kiki-Jiki and Pestermite on the human's battlefield as their turn begins. The pieces are
/// also in the library so that they are in the decklist, which keeps the shortcut for the game.
pub(super) fn kiki_jiki() -> Scenario {
    Scenario::new("Kiki-Jiki copies Pestermite")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE])
        .library(
            P0,
            &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE, ISLAND, ISLAND, ISLAND],
        )
        .library(P1, &[ISLAND; 5])
}

/// The answers the agent at `seat` made after the choice log's first `logged` entries.
pub(super) fn answers_of(game: &Game, logged: usize, seat: u8) -> usize {
    (game.replay().log[logged..].iter())
        .filter(
            |e| matches!(e, Entry::Choice(c) if c.what.as_ref().is_some_and(|w| w.player == seat)),
        )
        .count()
}

/// An opponent with nothing to cast or activate accepts the proposal, so the run passes for
/// them in every iteration: none of their answers is recorded after the run's entry.
#[test]
fn an_opponent_who_could_only_pass_accepts_and_no_iteration_is_live() {
    let (mut game, view) = recorded(&kiki_jiki());
    let found = offer_of(&view, KIKI_JIKI_MIRROR_BREAKER).expect("the shortcut is offered");
    let logged = game.replay().log.len();
    propose(&mut game, &view, found.offer, 5);
    to_human_or(&mut game, view);
    let runs = shortcut_entries(&game);
    assert_eq!(
        runs[0].responses,
        [Responded {
            seat: 1,
            response: ShortcutResponse::Accept
        }]
    );
    assert_eq!(runs[0].ran, 5);
    assert_eq!(answers_of(&game, logged, 1), 0);
}

/// An opponent holding Brainstorm with an Island to cast it could respond, so they decide
/// for themselves through the first iteration: their passes there are recorded, and the run
/// goes on to its count once they have passed.
#[test]
fn an_opponent_holding_an_instant_plays_the_first_iteration_live() {
    let scenario = kiki_jiki()
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[BRAINSTORM]);
    let (mut game, mut view) = prepared(&scenario, Box::new(Passes));
    while offer_of(&view, KIKI_JIKI_MIRROR_BREAKER).is_none() {
        view = pass_once(&mut game, &view);
    }
    let found = offer_of(&view, KIKI_JIKI_MIRROR_BREAKER).unwrap();
    let logged = game.replay().log.len();
    propose(&mut game, &view, found.offer, 5);
    to_human_or(&mut game, view);
    let runs = shortcut_entries(&game);
    assert_eq!(
        runs[0].responses,
        [Responded {
            seat: 1,
            response: ShortcutResponse::RespondAt(1)
        }]
    );
    assert_eq!(runs[0].ran, 5);
    assert!(answers_of(&game, logged, 1) > 0);
}

/// Walking Ballista's loop with its damage's target as an option: at an opponent, the
/// default, or at Ballista itself, which kills it in the first iteration.
static AIMED: ShortcutDef = ShortcutDef {
    card: WALKING_BALLISTA,
    summary: "Walking Ballista pings its target, lifelink gains you 1, and Heliod puts the counter back.",
    pieces: &[
        (HELIOD_SUN_CROWNED, Zone::Battlefield),
        (WALKING_BALLISTA, Zone::Battlefield),
    ],
    needs_one: &[],
    iteration: &[
        ShortcutStep::Activate {
            card: WALKING_BALLISTA,
            ability: ObjectAbility::own(2),
        },
        ShortcutStep::Pass,
        ShortcutStep::Pass,
    ],
    answers: &[ShortcutAnswer {
        purpose: Purpose::Target,
        pick: ShortcutPick::Named(WALKING_BALLISTA),
    }],
    options: &[ShortcutOption {
        label: "Target",
        alternatives: &[
            ShortcutAlternative {
                label: "An opponent",
                answers: &[ShortcutAnswer {
                    purpose: Purpose::Target,
                    pick: ShortcutPick::Opponent,
                }],
            },
            ShortcutAlternative {
                label: "Walking Ballista",
                answers: &[ShortcutAnswer {
                    purpose: Purpose::Target,
                    pick: ShortcutPick::Named(WALKING_BALLISTA),
                }],
            },
        ],
    }],
    outcome: ShortcutOutcome::Win,
};

static AIMED_ONLY: &[&ShortcutDef] = &[&AIMED];

/// The offer tries each alternative: the opponent wins, and Ballista aimed at itself does not,
/// so a proposal that picks it, or an alternative the option does not have, is refused, and
/// the default's proposal wins the game.
#[test]
fn a_proposal_picking_an_alternative_that_does_not_work_is_refused() {
    let (mut game, view) = recorded_among(&ballista(2), &[0], AIMED_ONLY, main_priority);
    let view = give_lifelink(&mut game, view);
    let found = offer_of(&view, WALKING_BALLISTA).expect("the shortcut is offered");
    let works: Vec<bool> = (found.options[0].alternatives.iter())
        .map(|a| a.works)
        .collect();
    assert_eq!(works, [true, false]);
    for picks in [vec![1], vec![2], vec![0, 0]] {
        let request = vellum_session::ipc::ProposeRequest {
            picks,
            ..proposal(&view, found.offer, 0)
        };
        assert_eq!(
            game.propose(&request),
            Err(SessionError::NoShortcut { offer: found.offer })
        );
    }
    let request = vellum_session::ipc::ProposeRequest {
        picks: vec![0],
        ..proposal(&view, found.offer, 0)
    };
    game.propose(&request).unwrap();
    let end = to_human_or(&mut game, view);
    assert!(
        matches!(end.status, Status::Over { outcome: OutcomeView::Win { winner, .. } } if winner == Side::YOU),
        "{:?}",
        end.status
    );
    assert_eq!(shortcut_entries(&game)[0].picks, [0]);
}

/// In a game of three, the Ballista loop offers both opponents, the next in turn order first.
/// Proposed at the second, it drains them first, then the other, and a save of the game
/// replays the run to the same end.
#[test]
fn the_chosen_opponent_is_the_ballista_loops_target_in_a_game_of_three() {
    let scenario = ballista(2).seats(3).library(P2, &[ISLAND; 5]);
    let (mut game, view) = recorded_among(&scenario, &[0], SHORTCUTS, main_priority);
    let view = give_lifelink(&mut game, view);
    let found = offer_of(&view, WALKING_BALLISTA).expect("the shortcut is offered");
    assert_eq!(found.opponents, [Side::new(1), Side::new(2)]);
    let request = vellum_session::ipc::ProposeRequest {
        opponent: Some(Side::new(2)),
        ..proposal(&view, found.offer, 0)
    };
    game.propose(&request).unwrap();
    let end = to_human_or(&mut game, view);
    assert!(
        matches!(end.status, Status::Over { outcome: OutcomeView::Win { winner, .. } } if winner == Side::YOU),
        "{:?}",
        end.status
    );
    // The first opponent out leaves a game that goes on; the last one's loss ends it.
    let first_loser = (end.events.iter()).find_map(|e| match e {
        GameEvent::LeftGame { player, .. } | GameEvent::Lose { player } => Some(*player),
        _ => None,
    });
    assert_eq!(first_loser, Some(Side::new(2)), "{:?}", end.events);
    let runs = shortcut_entries(&game);
    assert_eq!(runs[0].opponent, Some(2));
    assert_eq!(runs[0].responses.len(), 2);

    let bytes = game.replay().to_bytes().unwrap();
    let file: ReplayFile =
        vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
            .unwrap();
    let (again, reloaded) =
        Game::replay_exactly_with_shortcuts(&CARDS, &file, SESSION, SHORTCUTS).unwrap();
    assert_eq!(reloaded.status, end.status);
    assert_eq!(again.state_hash(), game.state_hash());
}

/// Each human seat is offered its own shortcuts at its priority: the first Acererak with
/// Aluren, and the second, at a priority of theirs in the same turn, Kiki-Jiki with Pestermite.
#[test]
fn both_human_seats_are_offered_their_shortcuts() {
    let scenario = acererak(ALUREN, 30)
        .battlefield(P1, &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE])
        .library(
            P1,
            &[KIKI_JIKI_MIRROR_BREAKER, PESTERMITE, ISLAND, ISLAND, ISLAND],
        );
    let casts = |view: &PlayerView| {
        (decision(view).candidates.iter())
            .any(|c| matches!(c.option, vellum_session::protocol::Candidate::Cast { .. }))
    };
    let (mut game, view) = recorded_with(&scenario, &[0, 1], casts);
    assert!(
        offer(&view).is_some(),
        "the first human is offered Acererak"
    );
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps < 100, "the second human is never offered Kiki-Jiki");
        let open = game.open().expect("a human decides");
        let seat = open.decider().expect("a seat decides");
        let seen = game.view_for(seat);
        if seat == Seat::P1 && offer_of(&seen, KIKI_JIKI_MIRROR_BREAKER).is_some() {
            break;
        }
        let pass = (decision(&seen).candidates.iter())
            .position(|c| matches!(c.option, vellum_session::protocol::Candidate::Pass))
            .unwrap_or(0);
        game.choose(
            open.answer(open.id(), CandidateIndex(u16::try_from(pass).unwrap()))
                .unwrap(),
        );
        to_human_or(&mut game, seen);
    }
}
