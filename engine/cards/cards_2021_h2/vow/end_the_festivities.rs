// Generated from the card store by `just card header`: notes go below the end marker.
//! End the Festivities {R}
//! Sorcery
//!
//! End the Festivities deals 1 damage to each opponent and each creature and planeswalker they
//! control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndTheFestivities
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_opponent(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ),
        amount: Amount::Fixed(1),
    })])
    .card();
