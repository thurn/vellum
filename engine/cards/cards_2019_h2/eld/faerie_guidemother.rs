// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Guidemother {W}
//! Creature — Faerie, 1/1
//!
//! Flying
//!
//! Gift of the Fae {1}{W}
//! Sorcery — Adventure
//!
//! Target creature gets +2/+1 and gains flying until end of turn. (Then exile this card. You may
//! cast the creature later from exile.)
// End of the generated card header.
// Phase draft 080ff891324a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FaerieGuidemother,
    PrintedShape::FaerieGuidemother,
    &[
        Printed::FaerieGuidemother.keywords(Keywords::FLYING),
        Printed::GiftOfTheFae.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 1),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ))]),
    ],
);
