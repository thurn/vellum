// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Guildpact {3}{W}
//! Creature — Spirit, 2/3
//!
//! Protection from monocolored
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfTheGuildpact
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::MONOCOLORED)],
    })])
    .card();
