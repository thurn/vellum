// Generated from the card store by `just card header`: notes go below the end marker.
//! Concealed Courtyard
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Provisional (unread 0374dd71e0e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcealedCourtyard
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();
