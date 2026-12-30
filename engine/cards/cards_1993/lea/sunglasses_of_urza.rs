// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunglasses of Urza {3}
//! Artifact
//!
//! You may spend white mana as though it were red mana.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunglassesOfUrza
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::SpendColorAsColor {
            from: ManaColor::White,
            to: ManaColor::Red,
        },
        when: When::AsUsual,
    })])
    .card();
