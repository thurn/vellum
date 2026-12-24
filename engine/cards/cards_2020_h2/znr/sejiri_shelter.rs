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
// Provisional (unread 6861e245d8e5, rulings, ui): `just set debt` says what is left to settle.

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
