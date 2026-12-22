// Generated from the card store by `just card header`: notes go below the end marker.
//! Decanter of Endless Water {3}
//! Artifact
//!
//! You have no maximum hand size.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 6e36efa158c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecanterOfEndlessWater
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
