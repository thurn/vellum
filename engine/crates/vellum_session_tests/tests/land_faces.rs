//! The choice between casting a modal double-faced card and playing its other face as a land.

use crate::play::Play;

use vellum_cards::names::{BALA_GED_RECOVERY, FOREST, GRIZZLY_BEARS};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Side, ZoneName};

const RECOVERY: Scenario = Scenario::new("land face")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[BALA_GED_RECOVERY])
    .battlefield(P0, &[FOREST; 3])
    .graveyard(P0, &[GRIZZLY_BEARS])
    .library(P0, &[FOREST; 6])
    .library(P1, &[FOREST; 6]);

/// Each way shows a face with its own name, so no label repeats it, as none stands under the two
/// halves of an Adventure card. Cancel returns to the priority with the land play unspent, and
/// the land way puts the back face onto the battlefield.
#[test]
fn the_faces_of_a_modal_double_faced_card_stand_without_labels() {
    let mut play = Play::scenario(&RECOVERY);
    let card = play.named(BALA_GED_RECOVERY, ZoneName::Hand, Side::YOU)[0];
    let priority = play.prompt();
    assert!(
        play.on(card).is_some(),
        "the choice between the faces opens"
    );
    let ShapeBody::Mode { displays, .. } = &play.decision().prompt.body else {
        panic!("expected the ways");
    };
    assert_eq!(displays.len(), 2);
    for way in displays {
        assert!(way.captions.is_empty() && !way.label_below, "{way:?}");
    }
    assert_eq!(play.press(ButtonId::Decline), Some(priority));
    play.on(card);
    let land = (play.decision().candidates.iter())
        .position(|c| matches!(c.option, Candidate::PlayLand { .. }))
        .and_then(|index| u16::try_from(index).ok())
        .expect("the land play is still offered");
    play.press(ButtonId::Option { index: land });
    let sanctuary = play.named("Bala Ged Sanctuary", ZoneName::Battlefield, Side::YOU);
    assert_eq!(sanctuary.len(), 1);
}
