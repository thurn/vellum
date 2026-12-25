//! The prompt of a cost that sacrifices any number of permanents from one up (Radiant Lotus's
//! "Sacrifice one or more artifacts"), answered by clicks: it can't be submitted with none, and
//! permanents just alike are each a pick of their own. And the prompt of bargain's sacrifice, which
//! asks its player even when only one permanent can be given up.

use crate::play;

use play::Play;
use vellum_cards::names::{
    BESEECH_THE_MIRROR, ELITE_SPELLBINDER, GRIZZLY_BEARS, LEONIN_SCIMITAR, MOUNTAIN,
    OB_NIXILIS_THE_ADVERSARY, RADIANT_LOTUS, SNUBHORN_SENTRY, SWAMP,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};

const THREE_ALIKE: Scenario = Scenario::new("three artifacts just alike")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            RADIANT_LOTUS,
            LEONIN_SCIMITAR,
            LEONIN_SCIMITAR,
            LEONIN_SCIMITAR,
        ],
    );

/// Goes to the sacrifice prompt, submits the first `n` Scimitars and gives how many are left.
fn sacrificed(n: usize) -> usize {
    let mut play = Play::scenario(&THREE_ALIKE);
    let scimitars = play.named(LEONIN_SCIMITAR, ZoneName::Battlefield, Side::YOU);
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    play.choose(|c| matches!(c, Candidate::Player { .. }));
    assert!(play.decision().prompt.is(Purpose::Sacrifice));
    let none = play.prompt();
    assert!(none.contains("Sacrifice one or more artifacts."), "{none}");
    assert!(none.contains("picked 0 of 1..4"), "{none}");
    assert!(none.contains("cancel[Cancel] confirm(Submit 0)"), "{none}");
    for &scimitar in &scimitars[..n] {
        play.on(scimitar);
    }
    let picked = play.prompt();
    assert!(picked.contains(&format!("Submit {n}")), "{picked}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert!(play.decision().prompt.is(Purpose::ManaColor));
    play.named(LEONIN_SCIMITAR, ZoneName::Battlefield, Side::YOU)
        .len()
}

#[test]
fn one_or_more_artifacts_are_submitted_together() {
    assert_eq!(sacrificed(1), 2);
    assert_eq!(sacrificed(2), 1);
    assert_eq!(sacrificed(3), 0);
}

/// P0 can bargain Beseech the Mirror, and the Scimitar is all that can be given up.
const LONE_BARGAIN: Scenario = Scenario::new("one permanent to give up for bargain")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            LEONIN_SCIMITAR,
            ELITE_SPELLBINDER,
        ],
    )
    .hand(P0, &[BESEECH_THE_MIRROR])
    .library(P0, &[SWAMP; 3]);

/// Arena asks for the one permanent that can be given up, lights it when it is pressed, and
/// sacrifices it once Submit is pressed (`Ex72dU81FNg` 1:12:32).
#[test]
fn the_only_permanent_for_bargain_is_picked_and_submitted() {
    let mut play = Play::scenario(&LONE_BARGAIN);
    let scimitar = play.named(LEONIN_SCIMITAR, ZoneName::Battlefield, Side::YOU)[0];
    let creature = play.named(ELITE_SPELLBINDER, ZoneName::Battlefield, Side::YOU)[0];
    let beseech = play.named(BESEECH_THE_MIRROR, ZoneName::Hand, Side::YOU)[0];
    play.on(beseech).expect("the click opens the ways to cast");
    let subtitle = &play.decision().prompt.subtitle;
    assert_eq!(crate::common::english(subtitle), "Choose options.");
    play.press(ButtonId::Decline);
    play.choose(|c| matches!(c, Candidate::Cast { costs, .. } if !costs.is_empty()));
    assert!(play.decision().prompt.is(Purpose::Sacrifice));
    assert_eq!(play.decision().candidates.len(), 1);
    let unpicked = play.prompt();
    assert!(
        unpicked.contains("Sacrifice an artifact, enchantment, or token."),
        "{unpicked}"
    );
    assert!(
        unpicked.contains("cancel[Cancel] confirm(Submit 0)"),
        "{unpicked}"
    );

    assert_eq!(play.on(creature), Some(unpicked), "it can't be given up");
    let picked = play.on(scimitar).expect("selecting does not submit");
    assert!(picked.contains("confirm[Submit 1]"), "{picked}");
    assert_eq!(play.object(scimitar).zone, ZoneName::Battlefield);
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!(play.object(scimitar).zone, ZoneName::Graveyard);
}

/// P0 can pay casualty X with either creature.
const CASUALTY_X: Scenario = Scenario::new("two creatures to give up for casualty X")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[SWAMP, MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS, SNUBHORN_SENTRY],
    )
    .hand(P0, &[OB_NIXILIS_THE_ADVERSARY]);

/// The creature chosen says what X is, so the prompt names no power and offers one with power 0.
#[test]
fn casualty_x_asks_for_a_creature_of_any_power() {
    let mut play = Play::scenario(&CASUALTY_X);
    play.choose(|c| matches!(c, Candidate::Cast { costs, .. } if !costs.is_empty()));
    assert!(play.decision().prompt.is(Purpose::Sacrifice));
    let asked = play.prompt();
    assert!(asked.contains("Sacrifice a creature."), "{asked}");
    let sentry = play.named(SNUBHORN_SENTRY, ZoneName::Battlefield, Side::YOU)[0];
    play.on(sentry).expect("selecting does not submit");
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert!(
        play.named(SNUBHORN_SENTRY, ZoneName::Battlefield, Side::YOU)
            .is_empty()
    );
}
