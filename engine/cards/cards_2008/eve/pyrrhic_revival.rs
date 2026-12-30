// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrrhic Revival {3}{W/B}{W/B}{W/B}
//! Sorcery
//!
//! Each player returns each creature card from their graveyard to the battlefield with an
//! additional -1/-1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyrrhicRevival
    .abilities(&[
        Ability::spell().effect(&Effect::OwnersPut(&put_onto_battlefield(&PutOnto {
            counters: &[(CounterKind::MinusOne, Amount::Fixed(1))],
            ..onto_battlefield(Objects::All {
                zone: Zone::Graveyard,
                filter: creature(),
            })
        }))),
    ])
    .card();
