//! What the player is shown of a conspire that a permanent gives their spells: the way to cast that
//! names it, from a hand and for a flashback cost, and the tag of the spell that paid for it.

use vellum_cards::names::{
    GRAY_OGRE, LIER_DISCIPLE_OF_THE_DROWNED, LIGHTNING_BOLT, MOUNTAIN, PLAINS, WORT_THE_RAIDMOTHER,
};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::protocol::{Candidate, PaidCost, Side, StackItem};

use crate::common::english;
use crate::play::Play;

const BASE: Scenario = Scenario::new("Wort beside a red creature")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[WORT_THE_RAIDMOTHER, GRAY_OGRE, MOUNTAIN])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// The words of each way to cast that the open decision offers, in its order.
fn ways(play: &Play) -> Vec<String> {
    (play.decision().candidates.iter())
        .filter(|candidate| matches!(candidate.option, Candidate::Cast { .. }))
        .map(|candidate| english(&candidate.label))
        .collect()
}

#[test]
fn the_way_that_pays_for_a_given_conspire_names_it() {
    let play = Play::scenario(&BASE.hand(P0, &[LIGHTNING_BOLT]));
    assert_eq!(
        ways(&play),
        ["Cast Lightning Bolt", "Cast Lightning Bolt with conspire"]
    );
}

#[test]
fn a_flashback_cast_that_pays_for_a_given_conspire_names_both() {
    const START: Scenario = BASE
        .permanents(P0, &[Permanent::new(LIER_DISCIPLE_OF_THE_DROWNED)])
        .graveyard(P0, &[LIGHTNING_BOLT]);
    let play = Play::scenario(&START);
    assert_eq!(
        ways(&play),
        [
            "Cast Lightning Bolt with flashback",
            "Cast Lightning Bolt with flashback with conspire"
        ]
    );
}

#[test]
fn a_spell_that_paid_for_a_given_conspire_has_its_tag() {
    let mut play = Play::scenario(&BASE.hand(P0, &[LIGHTNING_BOLT]));
    play.choose(|c| matches!(c, Candidate::Cast { costs, .. } if costs == &[0]));
    play.choose(|c| matches!(c, Candidate::Player { player } if *player != Side::YOU));
    let conspired = (play.view.stack.iter())
        .any(|item| matches!(item, StackItem::Spell { paid, .. } if paid == &[PaidCost::Conspire]));
    assert!(conspired);
}
