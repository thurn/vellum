// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Spray {R}
//! Instant
//!
//! Spark Spray deals 1 damage to any target.
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 470ab6dccf9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkSpray
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::cycling(mana("{R}")),
    ])
    .card();
