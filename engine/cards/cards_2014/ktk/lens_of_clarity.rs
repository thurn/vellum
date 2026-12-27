// Generated from the card store by `just card header`: notes go below the end marker.
//! Lens of Clarity {1}
//! Artifact
//!
//! You may look at the top card of your library and at face-down creatures you don't control any
//! time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LensOfClarity
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(
            PlayerRules::LOOK_AT_TOP_OF_LIBRARY.union(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
        ),
        when: When::AsUsual,
    })])
    .wordings(&[Wording::of(0).says_you_dont_control()])
    .card();
