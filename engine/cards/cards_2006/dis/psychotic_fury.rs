// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychotic Fury {1}{R}
//! Instant
//!
//! Target multicolored creature gains double strike until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 95011a41b898, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychoticFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Multicolored]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
