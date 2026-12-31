// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of the Ages {3}
//! Artifact
//!
//! Creatures with landwalk abilities can be blocked as though they didn't have those abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaffOfTheAges
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                what: Governed::BlockDespiteLandwalk(permanents(creature())),
                when: When::AsUsual,
            }
        },
    )])
    .card();
