// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightmine Field {2}{W}{W}
//! Enchantment
//!
//! Whenever one or more creatures attack, this enchantment deals damage to each of those creatures
//! equal to the number of attacking creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Attacking,
])));
pub static CARD: CardDef = Printed::LightmineField
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::EachPlayer,
        Filter::Any,
        Declared::ANY,
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::Carried),
        amount: ATTACKERS,
    })])
    .card();
