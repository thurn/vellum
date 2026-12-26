// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Rats {2}{B}
//! Creature — Rat, 1/1
//!
//! {X}: This creature deals X damage to each creature and each player. Spend only black mana on X.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptRats
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}"),
        &[CostPart::SpendOnlyOnX(ManaColor::Black)],
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::X,
    })])
    .card();
