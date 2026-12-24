// Generated from the card store by `just card header`: notes go below the end marker.
//! Descendant of Storms {W}
//! Creature — Human Soldier, 2/1
//!
//! Whenever this creature attacks, you may pay {1}{W}. If you do, it endures 1. (Put a +1/+1
//! counter on it or create a 1/1 white Spirit creature token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::DescendantOfStorms
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::MayPay {
            player: Players::You,
            cost: Cost::mana(mana("{1}{W}")),
        },
        if_then(
            Condition::Did,
            &Effect::Keyword(&endure(this(), Amount::Fixed(1))),
        ),
    ]))])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
