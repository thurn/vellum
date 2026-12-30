//! Paying to end the effect that made a creature an Aura, as the screens of both players and a save
//! see it: a button at the priority of the player who may pay, for each effect they can end, and an
//! answer that names the effect it ended.

use vellum_cards::names::{CALMING_LICID, PLAINS};
use vellum_cards::props::Prop;
use vellum_engine::card::Purpose;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Opt, Replay, Scratch, State, Step, TurnStep,
};
use vellum_engine::{apply, next};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};
use vellum_session::save::Chosen;

use crate::common::english;
use crate::play::{Play, position};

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
    assert_eq!(words(&play), ["Pay {W}: end Calming Licid"]);
    enchant(&mut play, Prop::Flier);
    assert_eq!(
        words(&play),
        [
            format!("Pay {{W}}: end Calming Licid on {}", Prop::Vanilla),
            format!("Pay {{W}}: end Calming Licid on {}", Prop::Flier),
        ]
    );
    let button = ends(&play)[1].1;
    assert_eq!(play.press(button), None, "the press answers the priority");
    while !play.decision().prompt.is(Purpose::Priority) {
        play.choose(|_| true);
    }
    assert!(play.view.stack.is_empty());
    assert_eq!(words(&play), ["Pay {W}: end Calming Licid"]);
}

fn decide(t: &GameTable, s: &mut State) -> Decision {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
    }
}

/// The choices of `d` that `wanted` accepts.
fn offered(d: &Decision, wanted: impl Fn(Opt) -> bool) -> Vec<Choice> {
    (0..d.len())
        .map(Choice::at)
        .filter(|&c| d.candidates.option(c).is_some_and(&wanted))
        .collect()
}

#[test]
fn a_saved_answer_names_the_effect_it_ended() {
    let (t, mut s) = position(&LICIDS);
    for _ in 0..40 {
        let d = decide(&t, &mut s);
        let ends = offered(&d, |o| matches!(o, Opt::EndEffect(_)));
        if ends.len() == 2 {
            for &c in &ends {
                let mut saved = Chosen::new(&t, &s, &d, c);
                // A later version may list the candidates in another order.
                saved.index = 0;
                assert_eq!(saved.find(&t, &s, &d), Some(c));
            }
            return;
        }
        let activates = offered(&d, |o| matches!(o, Opt::Activate { .. }));
        let c = if d.kind == DecisionKind::Target {
            // One of P1's creatures, which come after P0's.
            Choice::at(d.len() - 1)
        } else {
            activates.first().copied().unwrap_or(Choice(0))
        };
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, c);
    }
    panic!("two effects were never offered");
}
