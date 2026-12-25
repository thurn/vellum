// Generated from the card store by `just card header`: notes go below the end marker.
//! Vendetta {B}
//! Instant
//!
//! Destroy target nonblack creature. It can't be regenerated. You lose life equal to that
//! creature's toughness.
// End of the generated card header.
// Provisional (unread c02aa954412f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vendetta
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Toughness(target()),
            },
        ]))])
    .card();
