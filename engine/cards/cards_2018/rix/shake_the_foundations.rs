// Generated from the card store by `just card header`: notes go below the end marker.
//! Shake the Foundations {2}{R}
//! Instant
//!
//! Shake the Foundations deals 1 damage to each creature without flying.
//! Draw a card.
// End of the generated card header.
// Phase draft a4a986333bab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
