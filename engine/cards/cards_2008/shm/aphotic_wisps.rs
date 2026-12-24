// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphotic Wisps {B}
//! Instant
//!
//! Target creature becomes black and gains fear until end of turn. (It can't be blocked except by
//! artifact creatures and/or black creatures.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread d58ab08c32e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AphoticWisps
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetColors(Colors::BLACK),
                    Modification::AddKeywords(Keywords::FEAR),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
