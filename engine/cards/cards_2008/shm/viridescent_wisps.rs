// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridescent Wisps {G}
//! Instant
//!
//! Target creature becomes green and gets +1/+0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 8dcd327da516, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridescentWisps
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetColors(Colors::GREEN),
                    Modification::ModifyPt(1, 0),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
