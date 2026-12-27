//! The prompt of a spell's cost that taps any number of creatures (Burn at the Stake's "tap any
//! number of untapped creatures you control"), answered by clicks: it can be submitted with none,
//! and creatures just alike are each a pick of their own.

use crate::play;

use play::Play;
use vellum_cards::names::{BURN_AT_THE_STAKE, GRIZZLY_BEARS, MOUNTAIN};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};

const THREE_BEARS: Scenario = Scenario::new("three creatures to tap for a spell")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            MOUNTAIN,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ],
    )
    .hand(P0, &[BURN_AT_THE_STAKE]);

/// Casts the spell and submits the first `n` creatures: the damage it deals.
fn damage(n: usize) -> i64 {
    let mut play = Play::scenario(&THREE_BEARS);
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    play.choose(|c| matches!(c, Candidate::Player { .. }));
    assert!(play.decision().prompt.is(Purpose::TapCost));
    let none = play.prompt();
    assert!(
        none.contains("Tap any number of untapped creatures you control."),
        "{none}"
    );
    assert!(none.contains("picked 0 of 0..3"), "{none}");
    assert!(none.contains("cancel[Cancel] confirm[Submit 0]"), "{none}");
    for &bear in &bears[..n] {
        play.on(bear);
    }
    let picked = play.prompt();
    assert!(picked.contains(&format!("confirm[Submit {n}]")), "{picked}");
    play.press(ButtonId::Confirm);
    // With nothing left to do the turn may end, and the creatures untap, so the damage says how
    // many were tapped.
    20 - lowest_life(&play)
}

fn lowest_life(play: &Play) -> i64 {
    let players = play.view.players.sides();
    let lives = players.map(|(_, player)| player.life);
    lives.min().expect("two players")
}

#[test]
fn any_number_of_creatures_are_submitted_together() {
    assert_eq!([0, 1, 2, 3].map(damage), [0, 3, 6, 9]);
}
