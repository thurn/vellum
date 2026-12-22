// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Spray {R}
//! Instant
//!
//! Spark Spray deals 1 damage to any target.
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 470ab6dccf9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkSpray
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::cycling(mana("{R}")),
    ])
    .card();
