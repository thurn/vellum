// Generated from the card store by `just card header`: notes go below the end marker.
//! Restore the Peace {1}{W}{U}
//! Instant
//!
//! Return each creature that dealt damage this turn to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestoreThePeace
    .abilities(&[
        Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageAsSourceThisTurn,
        ])))),
    ])
    .card();
