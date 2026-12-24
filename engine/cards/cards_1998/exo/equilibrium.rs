// Generated from the card store by `just card header`: notes go below the end marker.
//! Equilibrium {1}{U}{U}
//! Enchantment
//!
//! Whenever you cast a creature spell, you may pay {1}. If you do, return target creature to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread 0f7497270ef8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Equilibrium
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &return_to_hand(target())),
    ]))])
    .card();
