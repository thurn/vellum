//! Paying to stop a delayed triggered ability from triggering, as the human's screen and a save
//! see it: the card of each ability they can stop glows at their priority, a click on it stops that
//! ability, and the saved answer names the ability it stopped.

use vellum_card::CounterKind;
use vellum_cards::names::{JACE_BELEREN, MOUNTAIN, QUENCHABLE_FIRE, VOLCANIC_ISLAND};
use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, GameTable, Opt, Replay, Scratch, State, Step, TurnStep};
use vellum_engine::{apply, next};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, ObjectId, Side, ZoneName};
use vellum_session::save::Chosen;
use vellum_session::script::Mark;

use crate::play::{Play, card, position};

// The one blue source also makes red, so the automatic payer keeps it back from the Fire's own
// cost however its ties between equal lands fall.
const FIRES: Scenario = Scenario::new("two Quenchable Fires")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[QUENCHABLE_FIRE, QUENCHABLE_FIRE])
    .battlefield(
        P0,
        &[
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            VOLCANIC_ISLAND,
        ],
    )
    .permanents(
        P0,
        &[Permanent::new(JACE_BELEREN).counters(CounterKind::Loyalty, 7)],
    )
    .library(P0, &[MOUNTAIN; 6])
    .library(P1, &[MOUNTAIN; 6]);

/// Casts a Quenchable Fire at what `aim` accepts and plays on until it has resolved.
fn burn(play: &mut Play, aim: impl Fn(&Candidate) -> bool) {
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while !play.decision().prompt.is(Purpose::Priority) || !play.view.stack.is_empty() {
        let candidates = &play.decision().candidates;
        if candidates.iter().any(|c| aim(&c.option)) {
            play.choose(&aim);
        } else if candidates.iter().any(|c| c.option == Candidate::Pass) {
            play.choose(|c| *c == Candidate::Pass);
        } else {
            play.choose(|_| true);
        }
    }
}

/// The Fires in the graveyard that glow, so that a click on one stops its ability.
fn glowing(play: &Play) -> Vec<ObjectId> {
    let marks = &play.decision().prompt.marks;
    assert!(
        !(play.decision().prompt.buttons.iter())
            .any(|b| matches!(b.id, ButtonId::Option { .. }))
    );
    (play.named(QUENCHABLE_FIRE, ZoneName::Graveyard, Side::YOU).into_iter())
        .filter(|&slot| {
            (marks.iter()).any(|m| m.on == card(slot) && m.mark == Mark::Eligible)
        })
        .collect()
}

#[test]
fn a_click_on_a_spell_in_the_graveyard_stops_its_own_ability() {
    let mut play = Play::scenario(&FIRES);
    assert!(glowing(&play).is_empty());
    burn(&mut play, |c| *c == Candidate::Player { player: Side::YOU });
    let first = glowing(&play);
    assert_eq!(first.len(), 1);
    let jace = play.named(JACE_BELEREN, ZoneName::Battlefield, Side::YOU)[0];
    burn(&mut play, |c| *c == Candidate::Object { slot: jace });
    let both = glowing(&play);
    assert_eq!(both.len(), 2);
    let turn = play.view.turn.number;
    let second = *both.iter().find(|slot| **slot != first[0]).unwrap();
    assert_eq!(play.on(second), None, "the click answers the priority");
    while !play.decision().prompt.is(Purpose::Priority) {
        play.choose(|_| true);
    }
    // The one blue source is spent, nothing is on the stack and it is still the human's priority.
    assert!(play.view.stack.is_empty());
    assert_eq!(play.view.turn.number, turn);
    assert!(glowing(&play).is_empty());
}

/// Plays the engine's game on until `wanted` is offered, and takes it.
fn take(t: &GameTable, s: &mut State, wanted: impl Fn(Opt) -> bool) {
    let mut scratch = Scratch::new();
    for _ in 0..40 {
        let d = decide(t, s);
        let found = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c).is_some_and(&wanted));
        apply(s, t, &mut scratch, &mut Replay, found.unwrap_or(Choice(0)));
        if found.is_some() {
            return;
        }
    }
    panic!("the option was never offered");
}

fn decide(t: &GameTable, s: &mut State) -> Decision {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
    }
}

#[test]
fn a_saved_answer_names_the_ability_it_stopped() {
    for alike in [false, true] {
        let (t, mut s) = position(&FIRES);
        for at_player in [true, alike] {
            take(&t, &mut s, |o| matches!(o, Opt::Cast { .. }));
            take(&t, &mut s, |o| match o {
                Opt::Player(player) => at_player && player == P0,
                Opt::Object(_) => !at_player,
                _ => false,
            });
            let waiting = s.delayed().len();
            while s.delayed().len() == waiting {
                decide(&t, &mut s);
                apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
            }
        }
        let d = decide(&t, &mut s);
        let offered: Vec<Choice> = (0..d.len())
            .map(Choice::at)
            .filter(|&c| matches!(d.candidates.option(c), Some(Opt::CancelDelayed(_))))
            .collect();
        assert_eq!(offered.len(), 2, "{d:?}");
        for &c in &offered {
            let mut saved = Chosen::new(&t, &s, &d, c);
            // A later version may list the candidates in another order.
            saved.index = 0;
            assert_eq!(saved.find(&t, &s, &d), Some(c), "alike: {alike}");
        }
    }
}
