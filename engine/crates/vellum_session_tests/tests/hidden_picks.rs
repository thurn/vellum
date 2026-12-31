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

/// Master of Predicaments keeps the controller's chosen hand card private while the damaged
/// player guesses "Greater than 4" or "4 or less": only the controller's view marks the chosen
/// card, neither the damaged player nor a third seat sees it, and the two-option mode tray has
/// neither option preselected.
const PREDICAMENTS: &Scenario = &Scenario::new("Master of Predicaments private guess views")
    .seats(3)
    .at(1, P0, TurnStep::BeginningOfCombat)
    .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
    .hand(P0, &[names::SERRA_ANGEL, names::ISLAND])
    .library(P0, &[names::ISLAND])
    .library(P1, &[names::ISLAND])
    .library(P2, &[names::ISLAND])
    .actions(&[
        Player(P0).attacks_with(names::MASTER_OF_PREDICAMENTS),
        Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        Player(P0).picks(names::SERRA_ANGEL),
        Player(P1).answers(DecisionKind::Mode, Pick::Number { n: 1 }),
        Player(P0).answers(DecisionKind::CastOffer, Pick::Pass),
    ]);

struct GuessSnapshot {
    picked: [Vec<ObjectView>; 3],
    labels: Vec<vellum_messages::Msg>,
    preselected: Vec<u8>,
}

struct GuessViews(Option<GuessSnapshot>);

impl DecisionVisitor for GuessViews {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.decider != Seat::P1
            || d.prompt.purpose != vellum_engine::card::Purpose::GuessManaValue
            || self.0.is_some()
        {
            return;
        }
        let thinking = Moment::Thinking {
            resolving: None,
            decision: None,
        };
        let p0 = picked(
            player_view(
                t,
                Observation::new(s, Seat::P0),
                thinking,
                StopsSetting::SMART,
                &[],
            )
            .objects,
        );
        let id = vellum_session::DecisionId {
            session: vellum_session::SessionId(1),
            seq: 1,
        };
        let deciding = Moment::Deciding(id, d, None);
        let p1_view = player_view(
            t,
            Observation::new(s, Seat::P1),
            deciding,
            StopsSetting::SMART,
            &[],
        );
        let p1 = picked(p1_view.objects);
        let p2 = picked(
            player_view(
                t,
                Observation::new(s, Seat::P2),
                thinking,
                StopsSetting::SMART,
                &[],
            )
            .objects,
        );
        let Status::Deciding { decision } = p1_view.status else {
            panic!("damaged player gets guess prompt");
        };
        let vellum_session::prompt::ShapeBody::Mode {
            selection: Some(selection),
            ..
        } = decision.prompt.body
        else {
            panic!("expected mode tray for guess prompt");
        };
        let labels = selection.options.iter().map(|o| o.label.clone()).collect();
        self.0 = Some(GuessSnapshot {
            picked: [p0, p1, p2],
            labels,
            preselected: selection.picked,
        });
    }
}

#[test]
fn mana_value_guess_keeps_hand_pick_private_from_guesser_and_third_player() {
    let mut seen = GuessViews(None);
    vellum_scenario::visit_with_layout(&CARDS, PREDICAMENTS, &mut seen)
        .unwrap_or_else(|e| panic!("{e}"));
    let GuessSnapshot {
        picked: [controller, guesser, third],
        labels,
        preselected,
    } = seen.0.expect("guess prompt");
    assert_eq!(controller.len(), 1, "controller sees their chosen card");
    assert_eq!(controller[0].zone, ZoneName::Hand);
    assert_eq!(controller[0].name.as_deref(), Some(names::SERRA_ANGEL));
    assert!(
        guesser.is_empty(),
        "damaged player must not see the private hand pick: {guesser:?}"
    );
    assert!(
        third.is_empty(),
        "third player must not see the private hand pick: {third:?}"
    );
    assert_eq!(
        labels,
        [
            vellum_messages::Msg::prompt_guess_mana_value_over(4),
            vellum_messages::Msg::prompt_guess_mana_value_at_most(4),
        ]
    );
    assert_eq!(preselected, [0, 0], "neither option may be preselected");
}

/// Each manifest dread shows just the current pair. The opponent sees the cards put into the
/// graveyard and the counters, but cannot identify either manifested card.
#[test]
fn repeated_manifest_dread_keeps_each_pair_private() {
    use vellum_cards::names::{
        COUNTERSPELL, FOREST, ISLAND, LLANOWAR_ELVES, PLAINS, SWAMP, VALGAVOTHS_ONSLAUGHT,
    };
    use vellum_session::prompt::ShapeBody;
    use vellum_session::protocol::Facing;

    let scenario = Scenario::new("manifest dread twice")
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[VALGAVOTHS_ONSLAUGHT, FOREST])
        .library(P0, &[ISLAND, COUNTERSPELL, PLAINS, LLANOWAR_ELVES, SWAMP]);
    let mut play = Play::scenario(&scenario);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    play.choose(|c| matches!(c, Candidate::Number { n: 2 }));
    let chosen =
        [([ISLAND, COUNTERSPELL], 0), ([PLAINS, LLANOWAR_ELVES], 1)].map(|(names, index)| {
            let ShapeBody::Pick { tray, .. } = &play.decision().prompt.body else {
                panic!("expected a pair of cards");
            };
            let pair = names.map(|name| play.named(name, ZoneName::Library, Side::YOU)[0]);
            assert_eq!(tray, &pair);
            let other = play.game.opponent_view();
            assert!(!matches!(other.status, Status::Deciding { .. }));
            assert!(
                !other
                    .objects
                    .iter()
                    .any(|o| pair.contains(&o.slot) && o.name.is_some())
            );
            assert_eq!(play.on(pair[index]), None);
            pair[index]
        });
    let other = play.game.opponent_view();
    for name in [COUNTERSPELL, PLAINS] {
        assert!(
            other
                .objects
                .iter()
                .any(|o| o.zone == ZoneName::Graveyard && o.name.as_deref() == Some(name))
        );
    }
    for slot in chosen {
        let back = other.objects.iter().find(|o| o.slot == slot).unwrap();
        assert_eq!(back.facing, Facing::Down);
        assert_eq!(back.name, None);
        assert_eq!(back.counters, play.object(slot).counters);
        assert_eq!(back.counters[0].count, 2);
    }
    let actions: Vec<_> = play
        .decision()
        .candidates
        .iter()
        .filter_map(|c| match c.option {
            Candidate::TurnFaceUp { slot } => Some(slot),
            _ => None,
        })
        .collect();
    assert_eq!(actions, [chosen[1]]);
}

/// The title of the question whether a named card is in a hand.
struct NamedGuess(Option<String>);

impl DecisionVisitor for NamedGuess {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.prompt.purpose != vellum_engine::card::Purpose::GuessCardInHand {
            return;
        }
        let id = vellum_session::DecisionId {
            session: vellum_session::SessionId(1),
            seq: 1,
        };
        let deciding = Moment::Deciding(id, d, None);
        let obs = Observation::new(s, d.player);
        let view = player_view(t, obs, deciding, StopsSetting::SMART, &[]);
        let Status::Deciding { decision } = view.status else {
            panic!("the guesser is asked");
        };
        self.0 = Some(crate::common::english(&decision.prompt.title));
    }
}

/// The opponent guesses about the card that was named, and not about the one numbered before it.
#[test]
fn a_guess_about_a_hand_names_the_card_that_was_named() {
    const SCENE: &Scenario = &Scenario::new("an opponent guesses whether a named card is in hand")
        .battlefield(P0, &[names::LIARS_PENDULUM, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::SERRA_ANGEL, names::FOREST])
        .actions(&[
            Player(P0).activates(names::LIARS_PENDULUM, 0),
            Resolve,
            Player(P0).names(names::SERRA_ANGEL),
            Player(P1).answers(DecisionKind::YesNo, Pick::Yes),
            Player(P0).answers(DecisionKind::YesNo, Pick::No),
        ]);
    let mut seen = NamedGuess(None);
    vellum_scenario::visit_with_layout(&CARDS, SCENE, &mut seen).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(seen.0.as_deref(), Some("Is Serra Angel in their hand?"));
}
