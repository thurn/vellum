// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wandering Rescuer {3}{W}{W}
//! Legendary Creature — Human Samurai Noble, 3/4
//!
//! Flash
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Double strike
//! Other tapped creatures you control have hexproof.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWanderingRescuer
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::DOUBLE_STRIKE)
            .union(Keywords::FLASH),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Tapped,
            creature_you_control(),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card();
