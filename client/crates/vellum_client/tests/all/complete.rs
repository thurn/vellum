//! The completer (`vellum_client::autoplay::Completer`) finishes a decision of each prompt shape
//! through the UI alone. A test reaches its decision by playing a seeded game or by starting
//! at a card scenario. It passes when the completer closes the decision within
//! `COMPLETER_ACTIONS` actions and the session sends the next view.
//!
//! A seeded test plays up to `SEEDS` games from the named deck, seat and starting seed.
//! A change to the interface can change which random actions a seed takes. Tests for prompts
//! that seeded games rarely reach start at a card scenario instead. The completion check
//! family covers the `Divide` prompt for damage or counters divided among recipients.

use vellum_client::autoplay::{
    Autoplay, COMPLETER_ACTIONS, Completed, Finished, REGULAR_WINDOW, Run, Start,
};
use vellum_protocol::prompt::shape_name;
use vellum_session::Seat;

/// How many seeds, from the one a test names, `completes` plays before it gives up on meeting the
/// decision.
const SEEDS: u64 = 8;

/// Plays `deck` from `seat` with seeds from `first` upward until a game meets a decision of the
/// viewer's whose prompt is `wanted`, written `shape/purpose` as `shape_name` and `Purpose::name`
/// write them ("candidates" for a prompt the session holds no state for), and asserts that the
/// completer finishes it, giving what it finished.
fn completes(deck: &str, first: u64, seat: Seat, wanted: &'static str, reorder: bool) -> Completed {
    let mut ended = Vec::new();
    for seed in first..first + SEEDS {
        let run = Run {
            seed,
            start: Start::Deck {
                deck: deck.to_owned(),
            },
            seat,
            size: REGULAR_WINDOW,
        };
        let finished = Autoplay::new(run.clone())
            .completing(Box::new(move |decision| {
                let shape = decision
                    .prompt
                    .body
                    .shape()
                    .map_or("candidates", shape_name);
                let key = format!("{shape}/{}", decision.prompt.purpose.name());
                (key == wanted).then_some(reorder)
            }))
            .play();
        // A game that fails before it meets the decision, such as at another decision's soft
        // lock, is the `client-autoplay` checks' to catch, so the search goes on to the next seed.
        match finished {
            Ok(Finished {
                completed: Some(completed),
                ..
            }) => return checked(&run, wanted, completed),
            Ok(finished) => ended.push(format!("`{}` (turn {})", run.command(), finished.turn)),
            Err(failure) => ended.push(format!("`{}` ({failure})", run.command())),
        }
    }
    panic!("no game met a {wanted} decision: {}", ended.join(", "))
}

/// Plays `card`/`scenario` from `seat`, handing its first decision to the completer, and
/// asserts that the completer finishes `wanted` within `COMPLETER_ACTIONS`.
fn completes_scenario(card: &str, scenario: &str, seat: Seat, wanted: &'static str) -> Completed {
    let run = Run {
        seed: 1,
        start: Start::Scenario {
            card: card.to_owned(),
            scenario: scenario.to_owned(),
        },
        seat,
        size: REGULAR_WINDOW,
    };
    let finished = Autoplay::new(run.clone())
        .play()
        .unwrap_or_else(|failure| panic!("`{}`: {failure}", run.command()));
    let completed = finished
        .completed
        .unwrap_or_else(|| panic!("`{}` finished no decision", run.command()));
    checked(&run, wanted, completed)
}

/// Asserts that the decision `run` handed to the completer is the `wanted` one and that the
/// completer closed it within `COMPLETER_ACTIONS`.
fn checked(run: &Run, wanted: &str, completed: Completed) -> Completed {
    assert!(
        completed.decision.contains(&format!("({wanted})")),
        "`{}` completed {}",
        run.command(),
        completed.decision
    );
    assert!(
        completed.actions <= COMPLETER_ACTIONS,
        "`{}`: {completed:?}",
        run.command()
    );
    completed
}

#[test]
fn the_completer_finishes_a_priority_pick() {
    let _ = completes("forgetful-fish", 1, Seat::P0, "pick/priority", false);
}

#[test]
fn the_completer_finishes_a_target_pick() {
    let _ = completes("legacy-deadguy-ale", 1, Seat::P1, "pick/target", false);
}

#[test]
fn the_completer_finishes_a_mode() {
    let _ = completes("forgetful-fish", 1, Seat::P1, "mode/act", false);
}

#[test]
fn the_completer_finishes_a_split() {
    let _ = completes("forgetful-fish", 1, Seat::P0, "split/put-back", false);
}

#[test]
fn the_completer_finishes_a_yes_or_no_question() {
    let _ = completes_scenario(
        "ponder",
        "notion-thief-replaces-ponders-draw-ask-3",
        Seat::P0,
        "yesNo/may-shuffle",
    );
}

#[test]
fn the_completer_finishes_a_number() {
    let _ = completes_scenario(
        "prismatic-ending",
        "with-two-colors-exiles-a-permanent-of-mana-value-2-0",
        Seat::P0,
        "number/x",
    );
}

#[test]
fn the_completer_finishes_a_payment() {
    let _ = completes("forgetful-fish", 1, Seat::P0, "pay/mana", false);
}

#[test]
fn the_completer_finishes_a_declaration() {
    let _ = completes(
        "legacy-badgermole-elves",
        1,
        Seat::P0,
        "declare/attack",
        false,
    );
}

#[test]
fn the_completer_finishes_an_order() {
    let _ = completes(
        "legacy-deadguy-ale",
        52,
        Seat::P0,
        "order/trigger-order",
        false,
    );
}

#[test]
fn the_completer_finishes_an_order_after_reordering_it() {
    let completed = completes(
        "legacy-deadguy-ale",
        52,
        Seat::P0,
        "order/trigger-order",
        true,
    );
    // The drag of the first trigger onto the last, and then Done.
    assert!(completed.actions >= 2, "{completed:?}");
}

#[test]
fn the_completer_finishes_a_catalog() {
    let _ = completes("forgetful-fish", 2, Seat::P1, "catalog/replace-word", false);
}
