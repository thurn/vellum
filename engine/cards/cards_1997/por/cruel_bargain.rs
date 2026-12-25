// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Bargain {B}{B}{B}
//! Sorcery
//!
//! Draw four cards. You lose half your life, rounded up.
// End of the generated card header.
// Provisional (unread f6cd31b1edc6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelBargain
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
