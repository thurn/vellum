// Generated from the card store by `just card header`: notes go below the end marker.
//! Jwari Disruption {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}.
//!
//! Jwari Ruins
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft 7750908ef7ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JwariDisruption,
    PrintedShape::JwariDisruption,
    &[
        Printed::JwariDisruption.abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))]),
        Printed::JwariRuins.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
    ],
);
