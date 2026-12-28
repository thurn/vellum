//! The prompts of a spell with teamwork (CR 702.194a): the choice to use it, and the creatures
//! tapped for it, whose total power Submit counts.

use crate::common::english;
use crate::play::Play;

use vellum_cards::names::{
    AGENT_MARIA_HILL, CRUEL_ALLIANCE, GRIZZLY_BEARS, HILL_GIANT, ISLAND, SWAMP,
};
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, CastingName, ObjectId, Side, ZoneName};

const TEAM: Scenario = Scenario::new("teamwork")
    .hand(P0, &[CRUEL_ALLIANCE])
    .battlefield(P0, &[AGENT_MARIA_HILL, HILL_GIANT, SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[GRIZZLY_BEARS])
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

/// What the confirm button of the open prompt says, and whether it can be pressed.
fn submit(play: &Play) -> (String, bool) {
    let buttons = &play.decision().prompt.buttons;
    let confirm = (buttons.iter()).find(|button| button.id == ButtonId::Confirm);
    let confirm = confirm.expect("a confirm button");
    (english(&confirm.label), confirm.enabled)
}

fn mine(play: &Play, name: &str) -> ObjectId {
    play.named(name, ZoneName::Battlefield, Side::YOU)[0]
}

/// The spell's own sentence stands over the table, without crew's "other", and Agent Maria Hill,
/// who triggers on it, may be tapped past the power the cost asks.
#[test]
fn a_teamwork_cost_is_paid_by_picking_creatures_and_confirmed() {
    let mut play = Play::scenario(&TEAM);
    play.choose(|candidate| {
        matches!(candidate, Candidate::Cast { casting_costs, .. }
            if casting_costs.iter().any(|cost| cost.kind == CastingName::Teamwork))
    });
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
    while !play.decision().prompt.is(Purpose::Crew) {
        play.choose(|candidate| *candidate == Candidate::Object { slot: bears });
    }
    assert_eq!(
        english(&play.decision().prompt.title),
        "Tap any number of creatures you control with total power 2 or more."
    );
    assert_eq!(submit(&play), ("Submit 0".to_owned(), false));
    for (name, label) in [(HILL_GIANT, "Submit 3"), (AGENT_MARIA_HILL, "Submit 5")] {
        let creature = mine(&play, name);
        play.on(creature);
        assert_eq!(submit(&play), (label.to_owned(), true));
    }
    play.press(ButtonId::Confirm);
    for name in [HILL_GIANT, AGENT_MARIA_HILL] {
        assert!(play.object(mine(&play, name)).tapped, "{name}");
    }
}
