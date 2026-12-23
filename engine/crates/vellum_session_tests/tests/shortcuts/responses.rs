//! Human seats answering a shortcut proposal: the seat asked sees it, the iteration it names
//! is the one it plays itself, the proposer may withdraw it while waiting, and an agent's
//! proposal reaches the human the same way.

use vellum_cards::names::{
    ACERERAK_THE_ARCHLICH, ALUREN, BRAINSTORM, HELIOD_SUN_CROWNED, ISLAND,
    KIKI_JIKI_MIRROR_BREAKER, PLAINS, WALKING_BALLISTA,
};
use vellum_cards::{CARDS, SHORTCUTS};
use vellum_engine::card::ShortcutDef;
use vellum_engine::state::CounterKind;
use vellum_engine::{Choice, Decision, Layout, Observation, Opt, Seat, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_search::shortcut::Proposal;
use vellum_search::{Agent, AgentDecision, Budget};
use vellum_session::protocol::{
    Candidate, GameEvent, OutcomeView, ShortcutResponse, Side, ZoneName,
};
use vellum_session::save::Responded;
use vellum_session::{CandidateIndex, Game, PlayerView, Prepared, SessionError, Status};

use super::proposals::{answers_of, kiki_jiki};
use super::{
    SESSION, acererak, decision, offer_of, propose, recorded_with, shortcut_entries, to_human_or,
};

/// Kiki-Jiki and Pestermite for the first human, and Brainstorm with an Island to cast it for
/// the second, a human too: a game of two humans, played to the first's priority where the
/// shortcut is offered.
fn two_humans() -> (Game, PlayerView) {
    let scenario = kiki_jiki()
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[BRAINSTORM]);
    recorded_with(&scenario, &[0, 1], |view| {
        offer_of(view, KIKI_JIKI_MIRROR_BREAKER).is_some()
    })
}

/// Acererak and Aluren for the first human, and nothing to cast or activate for the second, a
/// human too, at the first's priority where the shortcut is offered, which they propose.
fn acererak_put_to_a_human_who_could_only_pass() -> (Game, PlayerView) {
    let (mut game, view) = recorded_with(&acererak(ALUREN, 30), &[0, 1], |view| {
        offer_of(view, ACERERAK_THE_ARCHLICH).is_some()
    });
    let offer = offer_of(&view, ACERERAK_THE_ARCHLICH).unwrap().offer;
    propose(&mut game, &view, offer, 0);
    (game, view)
}

/// A human who could only pass is still shown the proposal ([CR 733.2b] lets each other player
/// accept or shorten it), and no iteration runs until they answer. Accepting runs the loop to
/// its end.
///
/// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
#[test]
fn a_human_who_could_only_pass_is_asked_before_the_loop_runs() {
    let (mut game, view) = acererak_put_to_a_human_who_could_only_pass();
    let Status::Proposed { proposal } = game.view_for(Seat::P1).status else {
        panic!("the second human sees the proposal");
    };
    assert_eq!(proposal.card, ACERERAK_THE_ARCHLICH);
    let waiting = game.view_for(Seat::P0);
    assert!(matches!(waiting.status, Status::AwaitingResponses { .. }));
    assert_eq!(waiting.players.at(Side::OPPONENT).life, 20);
    assert!(shortcut_entries(&game).is_empty());

    game.respond_shortcut(Seat::P1, ShortcutResponse::Accept)
        .unwrap();
    let end = to_human_or(&mut game, view);
    assert!(
        matches!(end.status, Status::Over { outcome: OutcomeView::Win { winner, .. } } if winner == Side::YOU),
        "{:?}",
        end.status
    );
    assert!(shortcut_entries(&game)[0].ran > 0);
}

/// A seat that could only pass, handed to the agent or played by the stand-in while the
/// proposal waits on it, accepts.
#[test]
fn a_seat_that_could_only_pass_is_accepted_for_once_no_human_answers_it() {
    let accepted = [Responded {
        seat: 1,
        response: ShortcutResponse::Accept,
    }];

    let (mut game, _) = acererak_put_to_a_human_who_could_only_pass();
    game.hand_to_agent(Seat::P1).unwrap();
    assert_eq!(shortcut_entries(&game)[0].responses, accepted);

    let (mut game, _) = acererak_put_to_a_human_who_could_only_pass();
    game.set_stand_in("random").unwrap();
    assert!(game.answer_by_stand_in());
    assert_eq!(shortcut_entries(&game)[0].responses, accepted);
}

/// Proposes Kiki-Jiki for five iterations in [`two_humans`], and returns the choice log's
/// length before it.
fn propose_five(game: &mut Game, view: &PlayerView) -> usize {
    let offer = offer_of(view, KIKI_JIKI_MIRROR_BREAKER).unwrap().offer;
    let logged = game.replay().log.len();
    propose(game, view, offer, 5);
    logged
}

/// How many Pestermite tokens `view` shows on the battlefield.
fn pestermite_tokens(view: &PlayerView) -> usize {
    (view.objects.iter())
        .filter(|o| o.zone == ZoneName::Battlefield && o.token)
        .count()
}

/// Plays on, the second human passing at each of their decisions, until the first decides,
/// and returns every event the first's views reported on the way and the view where the
/// second was first asked, if they were.
fn pass_for_second(game: &mut Game) -> (Vec<GameEvent>, Option<PlayerView>) {
    let mut events = Vec::new();
    let mut first_asked = None;
    loop {
        while let Some(view) = game.next_view() {
            events.extend(view.events);
        }
        let open = game.open().expect("a human decides");
        if open.decider() == Some(Seat::P0) {
            return (events, first_asked);
        }
        let seen = game.view_for(Seat::P1);
        let pass = (decision(&seen).candidates.iter())
            .position(|c| matches!(c.option, Candidate::Pass))
            .expect("the second human may pass");
        first_asked.get_or_insert(seen);
        game.choose(
            open.answer(open.id(), CandidateIndex(u16::try_from(pass).unwrap()))
                .unwrap(),
        );
    }
}

/// The second human, who could cast Brainstorm, is asked: they see the proposal, and the
/// proposer sees it waiting. Naming the third iteration runs the first two without asking
/// them, asks them in the third, with two tokens made, and the run goes on to its count once
/// they pass. The game log says which iteration they named.
#[test]
fn a_human_who_names_the_third_iteration_decides_in_it() {
    let (mut game, view) = two_humans();
    let logged = propose_five(&mut game, &view);
    let open = game.open().expect("the second human is asked");
    assert_eq!(open.decider(), Some(Seat::P1));
    let Status::Proposed { proposal } = game.view_for(Seat::P1).status else {
        panic!("the second human sees the proposal");
    };
    assert_eq!(proposal.proposer, Side::new(1));
    assert_eq!(proposal.card, KIKI_JIKI_MIRROR_BREAKER);
    assert_eq!(proposal.count, Some(5));
    assert!(matches!(
        game.view_for(Seat::P0).status,
        Status::AwaitingResponses { .. }
    ));
    // An answer by candidate does not answer a proposal.
    assert!(open.answer(open.id(), CandidateIndex(0)).is_err());

    game.respond_shortcut(Seat::P1, ShortcutResponse::RespondAt(3))
        .unwrap();
    let (events, first_asked) = pass_for_second(&mut game);
    let first_asked = first_asked.expect("the second human decides in the third iteration");
    assert_eq!(pestermite_tokens(&first_asked), 2);
    let runs = shortcut_entries(&game);
    assert_eq!(
        runs[0].responses,
        [Responded {
            seat: 1,
            response: ShortcutResponse::RespondAt(3)
        }]
    );
    assert_eq!(runs[0].ran, 5);
    assert!(answers_of(&game, logged, 1) > 0);
    assert!(
        events.contains(&GameEvent::RespondAt {
            player: Side::new(1),
            iteration: 3
        }),
        "{events:?}"
    );
}

/// Accepting runs the whole count without asking the second human anything.
#[test]
fn a_human_who_accepts_is_not_asked_during_the_run() {
    let (mut game, view) = two_humans();
    let logged = propose_five(&mut game, &view);
    game.respond_shortcut(Seat::P1, ShortcutResponse::Accept)
        .unwrap();
    let (_, first_asked) = pass_for_second(&mut game);
    assert!(first_asked.is_none());
    assert_eq!(shortcut_entries(&game)[0].ran, 5);
    assert_eq!(answers_of(&game, logged, 1), 0);
}

/// The proposer withdraws the proposal while the second human is asked: the same priority
/// opens to them again, offering the shortcut, and nothing is recorded. Only the proposer may
/// withdraw it, and only the seat asked may answer it.
#[test]
fn a_withdrawn_proposal_gives_the_proposer_back_the_same_priority() {
    let (mut game, view) = two_humans();
    let before = game.open().unwrap();
    let logged = propose_five(&mut game, &view);
    assert_eq!(
        game.cancel_proposal(Seat::P1),
        Err(SessionError::NotDeciding)
    );
    assert_eq!(
        game.respond_shortcut(Seat::P0, ShortcutResponse::Accept),
        Err(SessionError::NotDeciding)
    );
    game.cancel_proposal(Seat::P0).unwrap();
    assert_eq!(game.open(), Some(before));
    let again = game.view_for(Seat::P0);
    assert_eq!(decision(&again).id, decision(&view).id);
    assert!(offer_of(&again, KIKI_JIKI_MIRROR_BREAKER).is_some());
    assert_eq!(game.replay().log.len(), logged);
    assert!(matches!(
        game.view_for(Seat::P1).status,
        Status::WaitingForHuman
    ));
}

/// A seat handed to the agent while a proposal waits is answered as the agent answers it:
/// the second human, asked, decides for themselves from the first iteration. A proposer
/// handed to the agent who then withdraws goes on from the agent's decision, which no human
/// is asked.
#[test]
fn a_seat_handed_to_the_agent_while_a_proposal_waits_is_answered_for() {
    let (mut game, view) = two_humans();
    propose_five(&mut game, &view);
    game.hand_to_agent(Seat::P1).unwrap();
    assert_eq!(
        shortcut_entries(&game)[0].responses,
        [Responded {
            seat: 1,
            response: ShortcutResponse::RespondAt(1)
        }]
    );

    let (mut game, view) = two_humans();
    propose_five(&mut game, &view);
    game.hand_to_agent(Seat::P0).unwrap();
    game.cancel_proposal(Seat::P0).unwrap();
    assert_eq!(game.open(), None);
}

/// An agent that gives Walking Ballista lifelink with Heliod's ability once, and otherwise
/// passes, or takes each decision's first candidate. Ballista is the one permanent with
/// counters, Heliod has none.
#[derive(Default)]
struct LendsLifelink {
    lent: bool,
}

impl<L: Layout> Agent<L> for LendsLifelink {
    fn choose(&mut self, obs: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        let counted = |slot| obs.counters(slot).any();
        let pick = d.candidates.options().position(|o| match o {
            Opt::Activate { slot, .. } => !self.lent && !counted(slot),
            Opt::Object(slot) => counted(slot),
            _ => false,
        });
        let pick = pick.or_else(|| d.candidates.options().position(|o| o == Opt::Pass));
        if matches!(
            pick.and_then(|i| d.candidates.options().nth(i)),
            Some(Opt::Activate { .. })
        ) {
            self.lent = true;
        }
        Choice(u16::try_from(pick.unwrap_or(0)).unwrap())
    }
}

/// The agent's Heliod and Walking Ballista with two counters, and two Plains, as its turn
/// begins, against a human with an Island and `hand`.
fn agents_ballista(hand: &'static [&'static str]) -> Scenario {
    let permanents: &'static [Permanent] = Box::leak(Box::new([
        Permanent::new(HELIOD_SUN_CROWNED),
        Permanent::new(WALKING_BALLISTA).counters(CounterKind::PlusOne, 2),
        Permanent::new(PLAINS),
        Permanent::new(PLAINS),
    ]));
    Scenario::new("The agent's Heliod and Walking Ballista")
        .at(3, P1, TurnStep::Upkeep)
        .permanents(P1, permanents)
        .library(
            P1,
            &[HELIOD_SUN_CROWNED, WALKING_BALLISTA, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P0, &[ISLAND])
        .hand(P0, hand)
        .library(P0, &[ISLAND; 5])
}

/// With an agent's Ballista under Heliod and given lifelink, the agent proposes the Ballista
/// shortcut, which a stub stands in for the search's proposal with. The human is asked;
/// accepting it lets the run drain them, and the agent wins.
fn accept_the_agents_ballista(hand: &'static [&'static str]) {
    let ballista: &'static [&'static ShortcutDef] = Box::leak(
        (SHORTCUTS.iter().copied())
            .filter(|s| s.card == WALKING_BALLISTA)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    assert_eq!(ballista.len(), 1, "one shortcut repeats Walking Ballista");
    let (table, state) = vellum_scenario::position(&CARDS, &agents_ballista(hand)).unwrap();
    let random = vellum_search::agent("random").unwrap();
    let mut game = Game::prepared(
        Prepared {
            rolls: Vec::new(),
            agents: Prepared::across(Seat::P0, Box::new(LendsLifelink::default())),
            stand_in: (random.new)(&table, 2, Budget::DEFAULT),
            hand_over: None,
            scripted: false,
            table,
            state,
            human: Seat::P0,
            stops: vellum_session::StopsSetting::EXACT,
        },
        SESSION,
    );
    game.keep_shortcuts(ballista);
    game.stub_agent_proposals(Box::new(|seat| {
        (seat == Seat::P1).then(|| Proposal {
            shortcut: 0,
            count: None,
            picks: Vec::new(),
            opponent: None,
        })
    }));
    let mut steps = 0;
    let proposal = loop {
        steps += 1;
        assert!(steps < 100, "the agent never proposes the shortcut");
        let mut last = None;
        while let Some(view) = game.next_view() {
            last = Some(view);
        }
        let view = last.unwrap_or_else(|| game.view_for(Seat::P0));
        match view.status {
            Status::Proposed { proposal } => break proposal,
            Status::Deciding { .. } => {
                let pass = (decision(&view).candidates.iter())
                    .position(|c| matches!(c.option, Candidate::Pass))
                    .unwrap_or(0);
                game.choose(
                    game.answer(decision(&view).id, CandidateIndex(pass as u16))
                        .unwrap(),
                );
            }
            status => panic!("the game stands at {status:?}"),
        }
    };
    assert_eq!(proposal.proposer, Side::OPPONENT);
    assert_eq!(proposal.card, WALKING_BALLISTA);
    assert_eq!(proposal.count, None);
    game.respond_shortcut(Seat::P0, ShortcutResponse::Accept)
        .unwrap();
    let waiting = game.view_for(Seat::P0);
    let end = to_human_or(&mut game, waiting);
    assert!(
        matches!(end.status, Status::Over { outcome: OutcomeView::Win { winner, .. } } if winner == Side::OPPONENT),
        "{:?}",
        end.status
    );
    assert_eq!(shortcut_entries(&game)[0].seat, 1);
}

/// An agent's proposal reaches a human who could cast Brainstorm.
#[test]
fn an_agents_ballista_shortcut_is_proposed_to_the_human() {
    accept_the_agents_ballista(&[BRAINSTORM]);
}

/// An agent's proposal reaches a human who holds nothing, so could only pass.
#[test]
fn an_agents_ballista_shortcut_is_proposed_to_a_human_who_could_only_pass() {
    accept_the_agents_ballista(&[]);
}
