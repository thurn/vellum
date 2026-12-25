// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Contract {B}{B}{B}
//! Sorcery
//!
//! Draw four cards. You lose half your life, rounded up.
// End of the generated card header.
// Provisional (unread 49cf197da103, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalContract
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 4),
        Effect::LoseLife {
            player: you(),
            amount: Amount::Half {
                of: &Amount::Life(Players::You),
                round_up: true,
            },
        },
    ]))])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop])])
    .card();
