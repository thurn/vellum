//! The prompt of a cost that exiles any number of a graveyard's cards from one up (Corpseweft's
//! "Exile one or more creature cards from your graveyard"), answered by clicks: it can't be
//! submitted with none, takes no other card, and takes its cards in whatever order they are picked.

use crate::play;

use play::Play;
use vellum_cards::names::{
    CORPSEWEFT, CRAW_WURM, GRIZZLY_BEARS, HILL_GIANT, LIGHTNING_BOLT, SWAMP,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};

const GRAVEYARD: Scenario = Scenario::new("three creature cards and an instant")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[CORPSEWEFT, SWAMP, SWAMP])
    .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT, HILL_GIANT, CRAW_WURM])
    .library(P0, &[SWAMP; 3])
    .library(P1, &[SWAMP; 3]);

const ALIKE: Scenario = Scenario::new("three creature cards just alike")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[CORPSEWEFT, SWAMP, SWAMP])
    .graveyard(P0, &[GRIZZLY_BEARS; 3])
    .library(P0, &[SWAMP; 3])
    .library(P1, &[SWAMP; 3]);

/// The engine offers one of three cards just alike, and the player still says how many to exile.
#[test]
fn cards_just_alike_are_each_a_pick_of_their_own() {
    for n in 1..=3 {
        let mut play = Play::scenario(&ALIKE);
        play.choose(|c| matches!(c, Candidate::Activate { .. }));
        assert!(play.decision().prompt.is(Purpose::ExileCost));
        let none = play.prompt();
        assert!(none.contains("picked 0 of 1..3"), "{none}");
        assert!(none.contains("confirm(Submit 0)"), "{none}");
        let bears = play.named(GRIZZLY_BEARS, ZoneName::Graveyard, Side::YOU);
        // From the top down, against the order the engine takes them in.
        for &card in bears.iter().rev().take(n) {
            play.on(card).expect("selecting does not submit");
        }
        assert_eq!(play.press(ButtonId::Confirm), None);
        let exiled = play.named(GRIZZLY_BEARS, ZoneName::Exile, Side::YOU);
        assert_eq!(exiled.len(), n);
    }
}

/// Opens the prompt and submits `names`, picked in that order.
fn exiled(names: &[&str]) {
    let mut play = Play::scenario(&GRAVEYARD);
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    assert!(play.decision().prompt.is(Purpose::ExileCost));
    let none = play.prompt();
    assert_eq!(
        crate::common::english(&play.decision().prompt.subtitle),
        "Exile one or more creature cards."
    );
    assert!(none.contains("picked 0 of 1..3"), "{none}");
    assert!(none.contains("cancel[Cancel] confirm(Submit 0)"), "{none}");
    let bolt = play.named(LIGHTNING_BOLT, ZoneName::Graveyard, Side::YOU)[0];
    assert_eq!(play.on(bolt), Some(none), "an instant can't pay");
    for name in names {
        let card = play.named(name, ZoneName::Graveyard, Side::YOU)[0];
        play.on(card).expect("selecting does not submit");
    }
    let picked = play.prompt();
    let submit = format!("confirm[Submit {}]", names.len());
    assert!(picked.contains(&submit), "{picked}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    for name in [GRIZZLY_BEARS, HILL_GIANT, CRAW_WURM, LIGHTNING_BOLT] {
        assert_eq!(
            play.named(name, ZoneName::Exile, Side::YOU).len(),
            usize::from(names.contains(&name)),
            "{name}"
        );
    }
}

#[test]
fn one_or_more_creature_cards_are_exiled_together_in_any_order() {
    exiled(&[HILL_GIANT]);
    exiled(&[GRIZZLY_BEARS, CRAW_WURM]);
    exiled(&[CRAW_WURM, GRIZZLY_BEARS]);
    exiled(&[HILL_GIANT, GRIZZLY_BEARS, CRAW_WURM]);
}
