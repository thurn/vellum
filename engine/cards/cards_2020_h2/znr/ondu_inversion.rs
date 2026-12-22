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
// Phase draft 1e84a4597510: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
