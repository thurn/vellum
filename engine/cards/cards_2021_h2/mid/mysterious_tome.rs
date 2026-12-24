// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterious Tome {2}{U}
//! Artifact — Book
//!
//! {2}, {T}: Draw a card. Transform this artifact.
//!
//! Chilling Chronicle
//! Artifact — Book
//!
//! {1}, {T}: Tap target nonland permanent. Transform this artifact.
// End of the generated card header.
// Provisional (unread 0198b032675c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MysteriousTome,
    PrintedShape::MysteriousTome,
    &[
        Printed::MysteriousTome.abilities(&[Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[draw(you(), 1), transform(this())]))]),
        Printed::ChillingChronicle.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[Effect::Tap(target()), transform(this())]))]),
    ],
);
