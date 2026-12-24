// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowned Secrets {1}{U}
//! Enchantment
//!
//! Whenever you cast a blue spell, target player mills two cards.
// End of the generated card header.
// Provisional (unread e3bad676ff66, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownedSecrets
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2)),
    ])
    .card();
