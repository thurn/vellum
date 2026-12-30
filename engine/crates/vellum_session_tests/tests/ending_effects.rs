//! Paying to end the effect that made a creature an Aura, as the screens of both players and a save
//! see it: a button at the priority of the player who may pay, for each effect they can end, and an
//! answer that names the effect it ended.

use vellum_cards::names::{CALMING_LICID, DEMYSTIFY, PLAINS};
use vellum_cards::props::Prop;
use vellum_engine::card::Purpose;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Large, Layout, Observation, Opt, Replay, Scratch,
    State, Step, TurnStep,
};
use vellum_engine::{apply, next};
use vellum_scenario::{P0, P1, P2, P3, Scenario};
use vellum_session::prompt::{ButtonId, Held};
use vellum_session::protocol::{Candidate, Moment, Side, ZoneName, player_view};
use vellum_session::save::Chosen;
use vellum_session::script::Mark;
use vellum_session::{DecisionId, StopsSetting};

use crate::common::english;
use crate::play::{Casts, Play, SESSION, card, position};

const LICIDS: Scenario = Scenario::new("two Calming Licids")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[CALMING_LICID, CALMING_LICID, PLAINS, PLAINS, PLAINS, PLAINS],
    )
    .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// Makes a Licid an Aura that enchants the creature named `host`, and plays on until it is one.
fn enchant(play: &mut Play, host: &str) {
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    while !play.decision().prompt.is(Purpose::Priority) || !play.view.stack.is_empty() {
        let hosts = play.named(host, ZoneName::Battlefield, Side::OPPONENT);
        let targets =
            |c: &Candidate| matches!(c, Candidate::Object { slot } if hosts.contains(slot));
        let candidates = &play.decision().candidates;
        if candidates.iter().any(|c| targets(&c.option)) {
            play.choose(targets);
        } else if candidates.iter().any(|c| c.option == Candidate::Pass) {
            play.choose(|c| *c == Candidate::Pass);
        } else {
            play.choose(|_| true);
        }
    }
}

/// The words of the buttons that end an effect, and the buttons.
fn ends(play: &Play) -> Vec<(String, ButtonId)> {
    (play.decision().prompt.buttons.iter())
        .filter(|b| matches!(b.id, ButtonId::Option { .. }))
        .map(|b| (english(&b.label), b.id))
        .collect()
}

#[test]
fn each_effect_has_a_button_that_says_what_it_ends() {
    let mut play = Play::scenario(&LICIDS);
    assert!(ends(&play).is_empty());
    enchant(&mut play, Prop::Vanilla);
    let words = |play: &Play| ends(play).into_iter().map(|(w, _)| w).collect::<Vec<_>>();
    assert_eq!(words(&play), ["{W} End this effect (Calming Licid)"]);
    enchant(&mut play, Prop::Flier);
    assert_eq!(
        words(&play),
        [
            format!("{{W}} End this effect (Calming Licid) on {}", Prop::Vanilla),
            format!("{{W}} End this effect (Calming Licid) on {}", Prop::Flier),
        ]
    );
    let button = ends(&play)[1].1;
    assert_eq!(play.press(button), None, "the press answers the priority");
    while !play.decision().prompt.is(Purpose::Priority) {
        play.choose(|_| true);
    }
    assert!(play.view.stack.is_empty());
    assert_eq!(words(&play), ["{W} End this effect (Calming Licid)"]);
}

// The recording scripts the payment, so it never pauses on the button above Resolve.
#[test]
fn the_player_can_end_the_effect_in_response_to_a_spell() {
    let scenario = LICIDS
        .battlefield(P1, &[Prop::Vanilla, PLAINS])
        .hand(P1, &[DEMYSTIFY]);
    let mut play = Play::against(&scenario, Some(Box::new(Casts)));
    enchant(&mut play, Prop::Vanilla);
    // The opponent uses smart stops and may wait until the end step.
    for _ in 0..12 {
        if !play.view.stack.is_empty() {
            break;
        }
        play.choose(|c| matches!(c, Candidate::Pass | Candidate::Done));
    }
    assert_eq!(play.view.stack.len(), 1, "{}", play.prompt());
    let button = ends(&play)[0].1;
    assert_eq!(play.press(button), None);
    while !play.decision().prompt.is(Purpose::Priority) {
        play.choose(|_| true);
    }
    assert_eq!(play.view.stack.len(), 1);
    assert!(ends(&play).is_empty());
    for slot in play.named(CALMING_LICID, ZoneName::Battlefield, Side::YOU) {
        assert_eq!(play.object(slot).attached_to, None);
    }
}

// A recording checks reachability but cannot tell which of two identical Auras a click freed.
#[test]
fn clicking_one_of_two_auras_on_the_same_creature_ends_only_its_effect() {
    let mut play = Play::scenario(&LICIDS);
    enchant(&mut play, Prop::Vanilla);
    enchant(&mut play, Prop::Vanilla);
    let host = play.named(Prop::Vanilla, ZoneName::Battlefield, Side::OPPONENT)[0];
    let auras = play.named(CALMING_LICID, ZoneName::Battlefield, Side::YOU);
    assert_eq!(ends(&play).len(), 2);
    for &slot in &auras {
        assert_eq!(play.object(slot).attached_to, Some(host));
        assert!(
            play.decision()
                .prompt
                .marks
                .iter()
                .any(|m| m.on == card(slot) && m.mark == Mark::Eligible)
        );
    }
    assert_eq!(play.on(auras[1]), None);
    while !play.decision().prompt.is(Purpose::Priority) {
        play.choose(|_| true);
    }
    assert!(play.view.stack.is_empty());
    assert_eq!(play.object(auras[0]).attached_to, Some(host));
    assert_eq!(play.object(auras[1]).attached_to, None);
    assert_eq!(ends(&play).len(), 1);
}

fn decide<L: Layout>(t: &GameTable, s: &mut State<L>) -> Decision<L> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
    }
}

/// The choices of `d` that `wanted` accepts.
fn offered<L: Layout>(d: &Decision<L>, wanted: impl Fn(Opt<L>) -> bool) -> Vec<Choice> {
    (0..d.len())
        .map(Choice::at)
        .filter(|&c| d.candidates.option(c).is_some_and(&wanted))
        .collect()
}

fn with_two_auras<L: Layout>(t: &GameTable, s: &mut State<L>) -> Decision<L> {
    for _ in 0..40 {
        let d = decide(t, s);
        let ends = offered(&d, |o| matches!(o, Opt::EndEffect(_)));
        if ends.len() == 2 {
            return d;
        }
        let activates = offered(&d, |o| matches!(o, Opt::Activate { .. }));
        let c = if d.kind == DecisionKind::Target {
            // One of P1's creatures, which come after P0's.
            Choice::at(d.len() - 1)
        } else {
            activates.first().copied().unwrap_or(Choice(0))
        };
        apply(s, t, &mut Scratch::new(), &mut Replay, c);
    }
    panic!("two effects were never offered");
}

#[test]
fn a_saved_answer_names_the_effect_it_ended() {
    let (t, mut s) = position(&LICIDS);
    let d = with_two_auras(&t, &mut s);
    let ends = offered(&d, |o| matches!(o, Opt::EndEffect(_)));
    for &c in &ends {
        let mut saved = Chosen::new(&t, &s, &d, c);
        // A later version may list the candidates in another order.
        saved.index = 0;
        assert_eq!(saved.find(&t, &s, &d), Some(c));
    }
}

// The two-seat recordings cannot check a bystander's view of another player's payment.
#[test]
fn a_four_player_table_shows_the_auras_to_everyone_and_the_buttons_only_to_the_payer() {
    let scenario = LICIDS
        .seats(4)
        .library(P2, &[PLAINS; 6])
        .library(P3, &[PLAINS; 6]);
    let (t, mut s) =
        vellum_scenario::position_in::<Large>(&vellum_cards::CARDS, &scenario).unwrap();
    let d = with_two_auras(&t, &mut s);
    let id = DecisionId {
        session: SESSION,
        seq: 1,
    };
    let payer = player_view(
        &t,
        Observation::new(&s, P0),
        Moment::Deciding(id, &d, None),
        StopsSetting::SMART,
        &[],
    );
    let held = Held::opening(&payer, &s, &t, Some(&d)).expect("the payer has priority");
    assert_eq!(
        held.view()
            .buttons
            .iter()
            .filter(|b| matches!(b.id, ButtonId::Option { .. }))
            .count(),
        2
    );
    let attachments = |view: &vellum_session::PlayerView| {
        view.objects
            .iter()
            .filter_map(|o| o.attached_to.map(|host| (o.slot, host)))
            .collect::<Vec<_>>()
    };
    let visible = attachments(&payer);
    assert_eq!(visible.len(), 2);
    for seat in [P1, P2, P3] {
        let watcher = player_view(
            &t,
            Observation::new(&s, seat),
            Moment::WaitingForHuman {
                resolving: None,
                decision: Some(&d),
            },
            StopsSetting::SMART,
            &[],
        );
        assert!(Held::opening(&watcher, &s, &t, Some(&d)).is_none());
        assert_eq!(attachments(&watcher), visible);
    }
}
