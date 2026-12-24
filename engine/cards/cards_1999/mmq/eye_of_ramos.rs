// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Ramos {3}
//! Artifact
//!
//! {T}: Add {U}.
//! Sacrifice this artifact: Add {U}.
// End of the generated card header.
// Provisional (unread 793c1bd1150a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfRamos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Blue),
        ),
    ])
    .card();
