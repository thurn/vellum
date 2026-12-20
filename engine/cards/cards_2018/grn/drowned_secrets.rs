// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowned Secrets {1}{U}
//! Enchantment
//!
//! Whenever you cast a blue spell, target player mills two cards.
// End of the generated card header.
// Phase draft e3bad676ff66: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownedSecrets
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2)),
    ])
    .card();
