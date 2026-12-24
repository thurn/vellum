// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon of Destruction {3}{R}{R}
//! Instant
//!
//! Beacon of Destruction deals 5 damage to any target. Shuffle Beacon of Destruction into its
//! owner's library.
// End of the generated card header.
// Provisional (unread 0c3ec4ed3c43, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeaconOfDestruction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            shuffle_into(Players::OwnerOf(this()), this()),
        ]))])
    .card();
