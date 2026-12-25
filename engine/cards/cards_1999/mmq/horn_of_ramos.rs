// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of Ramos {3}
//! Artifact
//!
//! {T}: Add {G}.
//! Sacrifice this artifact: Add {G}.
// End of the generated card header.
// Provisional (unread b8eb0f3baed5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornOfRamos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Green),
        ),
    ])
    .card();
