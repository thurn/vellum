// Generated from the card store by `just card header`: notes go below the end marker.
//! Improvised Weaponry {2}{R}
//! Sorcery
//!
//! Improvised Weaponry deals 2 damage to any target. Create a Treasure token. (It's an artifact
//! with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 84f51c82015f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ImprovisedWeaponry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
