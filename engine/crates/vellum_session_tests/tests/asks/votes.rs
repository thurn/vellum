//! A voter chooses among the words, may decline an additional vote only, and nobody else is
//! asked or shown the prompt.

use super::*;
use vellum_engine::Opt;
use vellum_scenario::prelude::{DecisionKind, P0, P1, P2, Pick, Player, Resolve};
use vellum_session::prompt::{Click, Clicked, Held};
use vellum_session::script::Subject;

#[derive(Default)]
struct Votes {
    first: usize,
    additional: usize,
}

impl DecisionVisitor for Votes {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.prompt.purpose != Purpose::Vote {
            return;
        }
        let resolving = s.stack().last();
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
        let voter = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, resolving),
            StopsSetting::SMART,
            &[],
        );
        for seat in s.opponents_of(d.decider).in_seat_order() {
            let waiting = player_view(
                t,
                observe(s, t, &mut scratch, seat),
                Moment::WaitingForHuman {
                    decision: Some(d),
                    resolving,
                },
                StopsSetting::SMART,
                &[],
            );
            assert!(Held::opening(&waiting, s, t, Some(d)).is_none());
        }
        let additional = d.candidates.options().any(|option| option == Opt::Done);
        let mut held = Held::opening(&voter, s, t, Some(d)).unwrap();
        let buttons = held.view().buttons.clone();
        let labels: Vec<_> = buttons.iter().map(|b| english(&b.label)).collect();
        let words = usize::from(additional) + 2;
        assert_eq!(labels.len(), words, "{labels:?}");
        assert_eq!(labels.iter().any(|label| label == "Decline"), additional);
        assert!(buttons.iter().all(|button| button.enabled));
        for button in buttons {
            let click = Click::Button { button: button.id };
            let Clicked::Answers(mut run) = held.click(s, t, Some(d), click) else {
                panic!("a single press must cast or decline the vote");
            };
            let answer = run.answer(s, d).and_then(|c| d.candidates.option(c));
            let declines = english(&button.label) == "Decline";
            assert_eq!(answer == Some(Opt::Done), declines);
        }
        if additional {
            self.additional += 1;
        } else {
            self.first += 1;
        }
    }
}

#[test]
fn only_an_additional_vote_can_be_declined() {
    let mut votes = Votes::default();
    let (_, scenarios) = library::by_card()
        .find(|&(name, scenarios)| {
            name == names::THE_VALEYARD && scenarios.iter().any(|s| s.name.contains("votes"))
        })
        .unwrap();
    for scenario in scenarios {
        visit_with_layout(&CARDS, scenario, &mut votes).unwrap_or_else(|e| panic!("{e}"));
    }
    // The visitor checks each vote it sees. Scenarios come and go, so require only both kinds.
    assert!(votes.first > 0 && votes.additional > 0);
}

/// Whether a button declines an additional vote for a player, and how many votes had one.
#[derive(Default)]
struct PlayerVotes(Vec<bool>);

impl DecisionVisitor for PlayerVotes {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.prompt.purpose != Purpose::ChoosePlayer {
            return;
        }
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
        let voter = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, s.stack().last()),
            StopsSetting::SMART,
            &[],
        );
        // The answers that a press of an enabled button gives once `picked` is picked.
        let answers = |picked: Option<Side>| -> Vec<Option<Opt<L>>> {
            let mut held = Held::opening(&voter, s, t, Some(d)).unwrap();
            if let Some(player) = picked {
                let on = Subject::Player { player };
                assert!(matches!(
                    held.click(s, t, Some(d), Click::On { on }),
                    Clicked::Changed
                ));
            }
            let buttons = held.view().buttons.clone();
            (buttons.iter().filter(|button| button.enabled))
                .filter_map(|button| {
                    let click = Click::Button { button: button.id };
                    let Clicked::Answers(mut run) = held.click(s, t, Some(d), click) else {
                        return None;
                    };
                    Some(run.answer(s, d).and_then(|c| d.candidates.option(c)))
                })
                .collect()
        };
        self.0.push(answers(None).contains(&Some(Opt::Done)));
        let next = Some(Opt::Player(s.next_player(d.decider)));
        assert_eq!(answers(Some(Side::OPPONENT)), [next]);
    }
}

#[test]
fn an_additional_vote_for_a_player_can_be_declined() {
    const VERDICT: Scenario = Scenario::new("Mob Verdict with The Valeyard")
        .seats(3)
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::THE_VALEYARD,
            ],
        )
        .hand(P0, &[names::MOB_VERDICT])
        .interaction(&[names::MOB_VERDICT, names::THE_VALEYARD])
        .actions(&[
            Player(P0).casts(names::MOB_VERDICT),
            Resolve,
            Player(P0).chooses_player(Player(P1)),
            Player(P0).answers(DecisionKind::ChooseUpTo, Pick::Done),
            Player(P1).chooses_player(Player(P2)),
            Player(P2).chooses_player(Player(P1)),
            Player(P1).life(16),
            Player(P2).life(18),
        ]);
    let mut votes = PlayerVotes::default();
    visit_with_layout(&CARDS, &VERDICT, &mut votes).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(votes.0, [false, true, false, false]);
}

/// The open prompt names the voter, and the same question is public without its controls.
#[derive(Default)]
struct DelegatedVotes(usize);

impl DecisionVisitor for DelegatedVotes {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        let Some(voter) = d.prompt.votes_for() else {
            return;
        };
        let voter = vellum_engine::Seat::new(voter);
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
        let resolving = s.stack().last();
        let chooser_view = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, resolving),
            StopsSetting::SMART,
            &[],
        );
        let held = Held::opening(&chooser_view, s, t, Some(d)).unwrap();
        assert_eq!(chooser_view.vote_for, Some(Side::OPPONENT));
        assert_eq!(held.view().about_player, chooser_view.vote_for);
        assert_eq!(english(&held.view().subtitle), "Your opponent's vote");
        assert_eq!(held.view().buttons.len(), 2);
        assert!(
            chooser_view
                .players
                .at(Side::YOU)
                .designations
                .contains(&vellum_session::protocol::PlayerDesignation::ChoosesVotes,)
        );
        assert!(held.view().buttons.iter().all(|button| button.enabled));

        let voter_view = player_view(
            t,
            observe(s, t, &mut scratch, voter),
            Moment::WaitingForHuman {
                decision: Some(d),
                resolving,
            },
            StopsSetting::SMART,
            &[],
        );
        assert_eq!(voter_view.waiting_for, Some(Side::OPPONENT));
        assert_eq!(voter_view.vote_for, Some(Side::YOU));
        assert!(Held::opening(&voter_view, s, t, Some(d)).is_none());
        self.0 += 1;
    }
}

#[test]
fn a_delegated_vote_names_the_voter_from_both_seats() {
    const ILLUSION: &str = names::ILLUSION_OF_CHOICE;
    const PUNISHMENT: &str = names::CAPITAL_PUNISHMENT;
    const SCENARIO: Scenario = Scenario::new("The caster chooses for the other voter")
        .interaction(&[ILLUSION, PUNISHMENT])
        .hand(P0, &[ILLUSION, PUNISHMENT])
        .library(P0, &[names::ISLAND])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .actions(&[
            Player(P0).casts(ILLUSION),
            Resolve,
            Player(P0).casts(PUNISHMENT),
            Resolve,
            Player(P0).chooses_number(0),
            Player(P0).chooses_number(1),
        ]);
    let mut votes = DelegatedVotes::default();
    visit_with_layout(&CARDS, &SCENARIO, &mut votes).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(votes.0, 1);
}

/// The caster reads the name of each player they answer about, over "Friend" and "Foe", and that
/// player's portrait is the one lit. Nothing is said or lit for the other seats.
#[derive(Default)]
struct FriendOrFoe(Vec<Side>);

impl DecisionVisitor for FriendOrFoe {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.prompt.purpose != Purpose::OneOf {
            return;
        }
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
        let caster = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, s.stack().last()),
            StopsSetting::SMART,
            &[],
        );
        let held = Held::opening(&caster, s, t, Some(d)).unwrap();
        let about = held.view().about_player.unwrap();
        assert_eq!(caster.vote_for, Some(about));
        assert_eq!(english(&held.view().title), "Choose One");
        assert_eq!(english(&held.view().subtitle), about.label());
        assert_eq!(held.view().count, None);
        assert_eq!(held.view().buttons.len(), 2);

        let other = player_view(
            t,
            observe(s, t, &mut scratch, s.next_player(d.decider)),
            Moment::WaitingForHuman {
                decision: Some(d),
                resolving: s.stack().last(),
            },
            StopsSetting::SMART,
            &[],
        );
        assert_eq!(other.vote_for, None);
        self.0.push(about);
    }
}

#[test]
fn friend_or_foe_names_each_player_to_the_caster_alone() {
    const SCENARIO: Scenario = Scenario::new("Friend or foe is asked about each player in turn")
        .seats(3)
        .interaction(&[names::VIRTUSS_MANEUVER])
        .hand(P0, &[names::VIRTUSS_MANEUVER])
        .library(P0, &[names::ISLAND])
        .battlefield(P0, &[names::SWAMP; 3])
        .library(P1, &[names::ISLAND])
        .library(P2, &[names::ISLAND])
        .actions(&[
            Player(P0).casts(names::VIRTUSS_MANEUVER),
            Resolve,
            Player(P0).chooses_number(0),
            Player(P0).chooses_number(1),
            Player(P0).chooses_number(0),
        ]);
    let mut asked = FriendOrFoe::default();
    visit_with_layout(&CARDS, &SCENARIO, &mut asked).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(asked.0.len(), 3);
    assert_eq!(asked.0[0], Side::YOU);
}
