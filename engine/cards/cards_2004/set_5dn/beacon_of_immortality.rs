// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon of Immortality {5}{W}
//! Instant
//!
//! Double target player's life total. Shuffle Beacon of Immortality into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeaconOfImmortality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            set_life(
                target_player(),
                Amount::Times(2, &Amount::Life(target_player())),
            ),
            shuffle_into(Players::OwnerOf(this()), this()),
        ]))])
    .card();
