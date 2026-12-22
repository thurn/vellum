// Generated from the card store by `just card header`: notes go below the end marker.
//! Rolling Temblor {2}{R}
//! Sorcery
//!
//! Rolling Temblor deals 2 damage to each creature without flying.
//! Flashback {4}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 4d78a03e80ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
