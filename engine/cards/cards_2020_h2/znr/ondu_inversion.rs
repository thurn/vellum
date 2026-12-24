// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Inversion {6}{W}{W}
//! Sorcery
//!
//! Destroy all nonland permanents.
//!
//! Ondu Skyruins
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 1e84a4597510, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OnduInversion,
    PrintedShape::OnduInversion,
    &[
        Printed::OnduInversion.abilities(&[Ability::spell().effect(&destroy(permanents(
            Filter::Not(&Filter::Types(Types::LAND)),
        )))]),
        Printed::OnduSkyruins.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
