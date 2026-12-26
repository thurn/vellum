// Generated from the card store by `just card header`: notes go below the end marker.
//! Enemy of the Guildpact {4}{B}
//! Creature — Spirit, 4/2
//!
//! Protection from multicolored
// End of the generated card header.
// Provisional (unread 0fed1d896b7b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnemyOfTheGuildpact
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
    })])
    .card();
