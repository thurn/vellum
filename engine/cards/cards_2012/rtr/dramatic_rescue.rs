// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatic Rescue {W}{U}
//! Instant
//!
//! Return target creature to its owner's hand. You gain 2 life.
// End of the generated card header.
// Phase draft d52fc8a8ba3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DramaticRescue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 2)]))])
    .card();
