// Generated from the card store by `just card header`: notes go below the end marker.
//! Violet Pall {4}{B}
//! Kindred Instant — Faerie
//!
//! Destroy target nonblack creature. Create a 1/1 black Faerie Rogue creature token with flying.
// End of the generated card header.
// Provisional (unread 244a9239d99f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Violet Pall
static FAERIE_ROGUE: CardDef = Token::FaerieRogueTokenB.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::VioletPall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &FAERIE_ROGUE, 1),
        ]))])
    .card()
    .creating(&[&FAERIE_ROGUE]);
