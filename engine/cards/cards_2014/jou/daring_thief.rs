// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Thief {2}{U}
//! Creature — Human Rogue, 2/3
//!
//! Inspired — Whenever this creature becomes untapped, you may exchange control of target nonland
//! permanent you control and target permanent an opponent controls that shares a card type with it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringThief
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[nonland(), yours()])),
            TargetSpec::permanent(Filter::Whose(&Players::EachOpponent)).sharing_card_type_with(0),
        ])
        .effect(&may(you(), &exchange_control(target(), nth_target(1))))])
    .card();
