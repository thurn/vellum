// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishadan Cutpurse {2}{U}
//! Creature — Human Pirate, 1/1
//!
//! When this creature enters, each opponent sacrifices a permanent of their choice unless they pay
//! {1}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishadanCutpurse
    .abilities(&[when_enters(&each_may_pay(
        Players::EachOpponent,
        Cost::mana(mana("{1}")),
        &sacrifice_chosen(Players::Unpaid, Filter::Any, 1),
    ))])
    .card();
