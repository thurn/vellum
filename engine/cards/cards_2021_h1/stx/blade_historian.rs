// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade Historian {R/W}{R/W}{R/W}{R/W}
//! Creature — Human Cleric, 2/3
//!
//! Attacking creatures you control have double strike.
// End of the generated card header.
// Provisional (unread 15f0c6ff8832, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeHistorian
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
