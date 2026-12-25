// Generated from the card store by `just card header`: notes go below the end marker.
//! Meticulous Excavation {W}
//! Enchantment
//!
//! {2}{W}: Return target permanent you control to its owner's hand. If it has unearth, instead
//! exile it, then return that card to its owner's hand. Activate only during your turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeticulousExcavation
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}")))
        .target(&TargetSpec::permanent(yours()))
        .effect(&if_else(
            Condition::Is(target(), Filter::HasUnearth),
            &sequence(&[exile(target()), return_to_hand(those())]),
            &return_to_hand(target()),
        ))
        .during_your_turn()])
    .card();
