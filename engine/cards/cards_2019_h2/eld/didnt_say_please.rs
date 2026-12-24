// Generated from the card store by `just card header`: notes go below the end marker.
//! Didn't Say Please {1}{U}{U}
//! Instant
//!
//! Counter target spell. Its controller mills three cards.
// End of the generated card header.
// Provisional (unread 5f3a7801c399, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DidntSayPlease
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            mill(controller_of(target()), 3),
        ]))])
    .card();
