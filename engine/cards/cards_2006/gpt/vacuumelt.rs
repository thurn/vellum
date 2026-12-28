// Generated from the card store by `just card header`: notes go below the end marker.
//! Vacuumelt {2}{U}
//! Sorcery
//!
//! Replicate {2}{U} (When you cast this spell, copy it for each time you paid its replicate cost.
//! You may choose new targets for the copies.)
//! Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vacuumelt
    .casting(&[CastingOption::Replicate {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
    ])
    .card();
