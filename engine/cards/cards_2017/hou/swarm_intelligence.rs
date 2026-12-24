// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm Intelligence {6}{U}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, you may copy that spell. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (unread d4c41658babd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmIntelligence
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&may(you(), &copy_spell(Objects::TriggeredOn))),
    ])
    .card();
