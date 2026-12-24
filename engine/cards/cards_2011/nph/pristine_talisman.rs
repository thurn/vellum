// Generated from the card store by `just card header`: notes go below the end marker.
//! Pristine Talisman {3}
//! Artifact
//!
//! {T}: Add {C}. You gain 1 life.
// End of the generated card header.
// Provisional (unread 55ab5b366f23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PristineTalisman
    .abilities(&[Ability::mana_then(
        Cost::TAP,
        &sequence(&[
            add_mana(you(), ManaSet::one(ManaColor::Colorless)),
            gain_life(you(), 1),
        ]),
    )])
    .card();
