// Generated from the card store by `just card header`: notes go below the end marker.
//! Port Town
//! Land
//!
//! As this land enters, you may reveal a Plains or Island card from your hand. If you don't, this
//! land enters tapped.
//! {T}: Add {W} or {U}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Plains),
    Filter::Subtype(Subtype::Island),
]);

pub static CARD: CardDef = Printed::PortTown
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_reveal(&REVEALED)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
    ])
    .card();
