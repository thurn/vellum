// Generated from the card store by `just card header`: notes go below the end marker.
//! Tooth of Ramos {3}
//! Artifact
//!
//! {T}: Add {W}.
//! Sacrifice this artifact: Add {W}.
// End of the generated card header.
// Provisional (unread 8273a7f0a9a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToothOfRamos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::White),
        ),
    ])
    .card();
