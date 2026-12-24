// Generated from the card store by `just card header`: notes go below the end marker.
//! Embraal Gear-Smasher {2}{R}
//! Creature — Human Warrior, 2/3
//!
//! {T}, Sacrifice an artifact: This creature deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread 26e9882149d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbraalGearSmasher
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(2),
    })])
    .card();
