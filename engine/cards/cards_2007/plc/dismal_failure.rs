// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismal Failure {2}{U}{U}
//! Instant
//!
//! Counter target spell. Its controller discards a card.
// End of the generated card header.
// Provisional (unread 8ffefb997b26, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DismalFailure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            discard(controller_of(target()), 1),
        ]))])
    .card();
