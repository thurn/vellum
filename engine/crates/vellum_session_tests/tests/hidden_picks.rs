//! What each player sees of a hidden pick while the other player still has to pick
//! ([CR 101.4a]): "If an effect has each player choose a card in a hidden zone, such as their
//! hand or library, those cards may remain face down as they're chosen." Matching Arena, the
//! picker's view marks their own chosen card while it stays in hand, and the other player's
//! view does not mark which opposing slot was chosen. A permanent picked so is marked for
//! everyone.
//!
//! [CR 101.4a]: https://yawgatog.com/resources/magic-rules/#R1014a

use crate::common::fixtures::SHOW_AND_TELL;
use crate::play::Play;

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Decision, DecisionKind, GameTable, Layout, Observation, Seat, State, TurnStep,
};
use vellum_scenario::prelude::{Player, Resolve, advance_to};
use vellum_scenario::{DecisionVisitor, P0, P1, P2, Pick, Scenario};
use vellum_session::protocol::{Candidate, Moment, ObjectView, Side, ZoneName, player_view};
use vellum_session::{CandidateIndex, Status, StopsSetting};

fn picked(view: impl IntoIterator<Item = ObjectView>) -> Vec<ObjectView> {
    view.into_iter().filter(|o| o.hidden_pick).collect()
}

#[test]
fn a_hidden_pick_is_marked_only_for_its_picker() {
    let mut seen = None;
    vellum_scenario::visit(&CARDS, SHOW_AND_TELL, |t, s, d| {
        if d.decider != Seat::P1 || seen.is_some() {
            return;
        }
        let view = |viewer| {
            let moment = Moment::Thinking {
                resolving: None,
                decision: None,
            };
            let obs = Observation::new(s, viewer);
            picked(player_view(t, obs, moment, StopsSetting::SMART, &[]).objects)
        };
        seen = Some([view(Seat::P0), view(Seat::P1)]);
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let [mine, theirs] = seen.expect("player 1's pick");
    assert_eq!(mine.len(), 1, "the picker's view marks their pick");
    assert!(
        theirs.is_empty(),
        "the other player's view must not identify the opposing pick: {theirs:?}"
    );
    assert_eq!(mine[0].zone, ZoneName::Hand);
    assert_eq!(mine[0].name.as_deref(), Some(names::GRISELBRAND));
}

/// Two opponents of Rottenmouth Viper's controller each choose a permanent to sacrifice. Its
/// ruling: "Opponents will know what choices opponents earlier in turn order made, although
/// cards chosen to be discarded this way won't be revealed until they're discarded at the end of
/// the process."
const VIPER: &Scenario = &Scenario::new("two opponents choose for Rottenmouth Viper")
    .seats(3)
    .battlefield(P0, &[names::ROTTENMOUTH_VIPER])
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .hand(P1, &[names::FOREST])
    .battlefield(P2, &[names::WETLAND_SAMBAR])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(names::ROTTENMOUTH_VIPER),
        Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Resolve,
        Player(P1).picks_up_to(names::GRIZZLY_BEARS),
        Player(P2).done_picking(),
    ]);

/// Keeps the objects marked as picked in player 2's view when they first pick.
struct LaterPicker(Option<Vec<ObjectView>>);

impl DecisionVisitor for LaterPicker {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.decider == Seat::P2 && d.kind == DecisionKind::ChooseUpTo && self.0.is_none() {
            let moment = Moment::Thinking {
                resolving: None,
                decision: None,
            };
            let obs = Observation::new(s, Seat::P2);
            let view = player_view(t, obs, moment, StopsSetting::SMART, &[]);
            self.0 = Some(picked(view.objects));
        }
    }
}

#[test]
fn a_permanent_picked_to_be_sacrificed_is_marked_for_every_player() {
    let mut seen = LaterPicker(None);
    vellum_scenario::visit_with_layout(&CARDS, VIPER, &mut seen).unwrap_or_else(|e| panic!("{e}"));
    let seen = seen.0.expect("player 2's pick");
    let names: Vec<_> = seen.iter().map(|o| o.name.as_deref()).collect();
    assert_eq!(names, [Some(names::GRIZZLY_BEARS)]);
}

/// A session's view while the other player picks is drawn from the position the paused
/// resolution shows, whose own state holds no record of the picks: it must still mark the one
/// made.
#[test]
fn a_session_marks_the_humans_hidden_pick_while_the_opponent_picks() {
    let mut play = Play::scenario(SHOW_AND_TELL);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while play.decision().kind == vellum_session::protocol::Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    let griselbrand = play.named(names::GRISELBRAND, ZoneName::Hand, Side::YOU)[0];
    let decision = play.decision();
    let index = (decision.candidates.iter())
        .position(|c| c.option == Candidate::Object { slot: griselbrand })
        .expect("Griselbrand among the candidates");
    let answer = (play.game)
        .answer(decision.id, CandidateIndex(index as u16))
        .unwrap();
    play.game.choose(answer);
    let thinking: Vec<_> = std::iter::from_fn(|| play.game.next_view())
        .filter(|v| matches!(v.status, Status::Thinking))
        .map(|v| picked(v.objects))
        .collect();
    assert!(
        thinking.iter().any(|picks| picks.len() == 1
            && picks[0].slot == griselbrand
            && picks[0].zone == ZoneName::Hand),
        "a view while the opponent picks marks Griselbrand: {thinking:?}"
    );
}
