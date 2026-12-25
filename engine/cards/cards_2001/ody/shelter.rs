// Generated from the card store by `just card header`: notes go below the end marker.
//! Shelter {1}{W}
//! Instant
//!
//! Target creature you control gains protection from the color of your choice until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 4d03a6660827, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shelter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
