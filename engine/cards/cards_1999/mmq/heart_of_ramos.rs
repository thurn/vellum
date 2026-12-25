// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart of Ramos {3}
//! Artifact
//!
//! {T}: Add {R}.
//! Sacrifice this artifact: Add {R}.
// End of the generated card header.
// Provisional (unread e5302a15047c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartOfRamos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Red),
        ),
    ])
    .card();
