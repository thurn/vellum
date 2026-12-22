// Generated from the card store by `just card header`: notes go below the end marker.
//! Sejiri Shelter {1}{W}
//! Instant
//!
//! Target creature you control gains protection from the color of your choice until end of turn.
//!
//! Sejiri Glacier
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 6861e245d8e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SejiriShelter,
    PrintedShape::SejiriShelter,
    &[
        Printed::SejiriShelter.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ))]),
        Printed::SejiriGlacier.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
