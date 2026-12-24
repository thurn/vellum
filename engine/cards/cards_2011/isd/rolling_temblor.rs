// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Temblor {2}{R}
//! Sorcery
//!
//! Rolling Temblor deals 2 damage to each creature without flying.
//! Flashback {4}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 4d78a03e80ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollingTemblor
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(2),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}{R}"),
        parts: &[],
    }])
    .card();
