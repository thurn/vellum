// Generated from the card store by `just card header`: notes go below the end marker.
//! Shake the Foundations {2}{R}
//! Instant
//!
//! Shake the Foundations deals 1 damage to each creature without flying.
//! Draw a card.
// End of the generated card header.
// Provisional (unread a4a986333bab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShakeTheFoundations
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        },
        draw(you(), 1),
    ]))])
    .card();
