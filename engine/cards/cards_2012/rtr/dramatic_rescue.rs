// Generated from the card store by `just card header`: notes go below the end marker.
//! Dramatic Rescue {W}{U}
//! Instant
//!
//! Return target creature to its owner's hand. You gain 2 life.
// End of the generated card header.
// Provisional (unread d52fc8a8ba3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DramaticRescue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 2)]))])
    .card();
