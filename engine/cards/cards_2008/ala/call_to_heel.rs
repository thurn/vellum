// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to Heel {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand. Its controller draws a card.
// End of the generated card header.
// Provisional (unread 1729b884eb30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToHeel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            draw(controller_of(target()), 1),
        ]))])
    .card();
