// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Wisps {R}
//! Instant
//!
//! Target creature becomes red and gains haste until end of turn. (It can attack and {T} this
//! turn.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 59abcc29d513, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonWisps
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetColors(Colors::RED),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
