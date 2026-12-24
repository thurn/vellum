// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull of Ramos {3}
//! Artifact
//!
//! {T}: Add {B}.
//! Sacrifice this artifact: Add {B}.
// End of the generated card header.
// Provisional (unread f2af3a841f77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullOfRamos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Black),
        ),
    ])
    .card();
