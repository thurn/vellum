// Generated from the card store by `just card header`: notes go below the end marker.
//! Decanter of Endless Water {3}
//! Artifact
//!
//! You have no maximum hand size.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 6e36efa158c7, rulings, ui): `just set debt` says what is left to settle.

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
