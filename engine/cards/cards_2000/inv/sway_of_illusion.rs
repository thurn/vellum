// Generated from the card store by `just card header`: notes go below the end marker.
//! Sway of Illusion {1}{U}
//! Instant
//!
//! Any number of target creatures become the color of your choice until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwayOfIllusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
