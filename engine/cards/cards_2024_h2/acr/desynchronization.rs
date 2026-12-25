// Generated from the card store by `just card header`: notes go below the end marker.
//! Desynchronization {2}{U}{U}
//! Instant
//!
//! Return each nonland permanent that's not historic to its owner's hand. (Artifacts, legendaries,
//! and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Desynchronization
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            nonland(),
            Filter::Not(&Filter::Historic),
        ])))),
    ])
    .card();
