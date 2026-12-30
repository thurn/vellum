//! What each seat sees as another player helps to pay for a spell with assist
//! ([CR 702.132a](https://yawgatog.com/resources/magic-rules/#R702132a)).

use vellum_cards::CARDS;
use vellum_cards::names::{COUNTERSPELL, GAME_PLAN, ISLAND, PLAINS};
use vellum_engine::card::Purpose;
use vellum_engine::state::State;
use vellum_engine::{Decision, DecisionKind, GameTable, Layout, Observation, TurnStep};
use vellum_scenario::{Action, DecisionVisitor, P0, P1, P2, P3, Pick, Scenario};
use vellum_session::StopsSetting;
use vellum_session::prompt::{ButtonId, Click};
use vellum_session::protocol::{
    GameEvent, Moment, PaidCost, PlayerView, Side, StackItem, ZoneName, player_view,
};

use crate::play::{Casts, Play};

fn helped(item: &StackItem) -> Option<u64> {
    let StackItem::Spell { paid, .. } = item else {
        return None;
    };
    paid.iter().find_map(|cost| match *cost {
        PaidCost::Assist { mana } => Some(mana),
        _ => None,
    })
}

/// The caster chooses the third of four players, who pays three.
const PAID: Scenario = Scenario::new("the third player pays three")
    .seats(4)
    .hand(P0, &[GAME_PLAN])
    .battlefield(P0, &[ISLAND; 3])
    .battlefield(P1, &[ISLAND; 3])
    .battlefield(P2, &[ISLAND; 4])
    .actions(&[
        Action::cast(P0, GAME_PLAN),
        Action::answer(P0, DecisionKind::ChooseObject, Pick::Player { player: P2 }),
        Action::answer(P2, DecisionKind::Mode, Pick::Number { n: 3 }),
        Action::Resolve,
    ]);

/// How often a seat looked on while the helper was still to choose, and once they had said.
#[derive(Default)]
struct Onlookers {
    asked: usize,
    paid: usize,
}

impl DecisionVisitor for Onlookers {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        let choosing = matches!(d.prompt.purpose, Purpose::AssistHelper | Purpose::AssistPay);
        for viewer in [P0, P1, P2, P3] {
            let moment = Moment::Thinking {
                resolving: None,
                decision: None,
            };
            let obs = Observation::new(s, viewer);
            let view = player_view(t, obs, moment, StopsSetting::SMART, &[]);
            let Some(item) = view.stack.last() else {
                continue;
            };
            if choosing {
                assert_eq!(helped(item), None, "{viewer:?}");
                self.asked += 1;
            } else {
                assert_eq!(helped(item), Some(3), "{viewer:?}");
                self.paid += 1;
            }
        }
    }
}

/// Nobody sees a number while the helper chooses it, and afterwards every seat sees the same.
#[test]
fn every_seat_sees_what_the_helper_pays_only_once_they_have_said() {
    let mut seen = Onlookers::default();
    vellum_scenario::visit_with_layout(&CARDS, &PAID, &mut seen).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(seen.asked, 8, "four seats look on at both questions");
    assert_eq!(seen.paid, 4, "four seats see the spell that was paid for");
}

/// The opponent casts Game Plan with three Islands, and asks the human for help.
const HELPED: Scenario = Scenario::new("the opponent asks for help")
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P1, &[GAME_PLAN])
    .battlefield(P1, &[ISLAND; 3])
    .library(P1, &[ISLAND; 9])
    .battlefield(P0, &[ISLAND; 3])
    .library(P0, &[ISLAND; 9]);

fn asked_to_help() -> Play {
    let play = Play::with(&HELPED, Some(Box::new(Casts)), StopsSetting::EXACT);
    assert!(play.decision().prompt.is(Purpose::AssistPay));
    play
}

fn pay(play: &mut Play, n: u64) -> PlayerView {
    play.click(Click::Number { n, on: None });
    play.press(ButtonId::Confirm);
    play.view.clone()
}

/// A helper who pays by hand is offered their own lands alone, and those pay their part.
#[test]
fn a_helper_taps_their_own_lands_by_hand() {
    // Counterspell makes it matter which lands stay untapped.
    let board = HELPED
        .hand(P0, &[COUNTERSPELL])
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS, PLAINS])
        .battlefield(P1, &[ISLAND; 4]);
    let stops = StopsSetting {
        auto_tap: false,
        ..StopsSetting::SMART
    };
    let mut play = Play::with(&board, Some(Box::new(Casts)), stops);
    pay(&mut play, 2);
    assert!(
        play.decision().prompt.is(Purpose::Mana),
        "{}",
        play.prompt()
    );
    let caster = play.named(ISLAND, ZoneName::Battlefield, Side::OPPONENT)[0];
    let before = play.prompt();
    assert_eq!(play.on(caster).as_deref(), Some(before.as_str()));
    let plains = play.named(PLAINS, ZoneName::Battlefield, Side::YOU);
    for &slot in &plains {
        play.on(slot);
    }
    for slot in [caster, plains[0], plains[1]] {
        assert!(play.object(slot).tapped, "{slot} paid: {}", play.prompt());
    }
    for slot in play.named(ISLAND, ZoneName::Battlefield, Side::YOU) {
        assert!(!play.object(slot).tapped, "{slot} was not picked");
    }
}

/// The event of the cast carries the number, because an unanswered spell can resolve before
/// anyone is sent a view of the stack.
#[test]
fn the_cast_says_what_was_paid() {
    let view = pay(&mut asked_to_help(), 3);
    assert!(
        (view.events.iter())
            .any(|event| matches!(event, GameEvent::Cast { item, .. } if helped(item) == Some(3))),
        "{:?}",
        view.events
    );
}

/// The card of a cast that is undone glides back to the hand, as a canceled cast does for its own
/// caster. It does not break up on the stack, which shows a spell that an effect returned.
#[test]
fn an_undone_cast_flies_back_for_the_other_seat() {
    let view = pay(&mut asked_to_help(), 0);
    let script = view.script.as_ref().expect("a script").to_string();
    assert!(
        (script.lines()).any(|line| line.starts_with("fly ") && line.contains("stack>hand")),
        "{script}"
    );
    assert!(!script.contains("vanish"), "{script}");
}
