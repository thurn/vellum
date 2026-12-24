// Generated from the card store by `just card header`: notes go below the end marker.
//! Fumigate {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. You gain 1 life for each creature destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fumigate
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(creature())),
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();
