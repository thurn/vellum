// Generated from the card store by `just card header`: notes go below the end marker.
//! Devour in Shadow {B}{B}
//! Instant
//!
//! Destroy target creature. It can't be regenerated. You lose life equal to that creature's
//! toughness.
// End of the generated card header.
// Provisional (unread 9b25348fc9f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevourInShadow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Toughness(target()),
            },
        ]))])
    .card();
