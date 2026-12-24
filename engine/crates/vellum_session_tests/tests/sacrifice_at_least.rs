//! The prompt of a cost that sacrifices any number of permanents from one up (Radiant Lotus's
//! "Sacrifice one or more artifacts"), answered by clicks: it can't be submitted with none, and
//! permanents just alike are each a pick of their own.

use crate::play;

use play::Play;
use vellum_cards::names::{LEONIN_SCIMITAR, RADIANT_LOTUS};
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
