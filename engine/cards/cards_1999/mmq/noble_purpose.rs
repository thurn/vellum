// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Purpose {3}{W}{W}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage, you gain that much life.
// End of the generated card header.
// Provisional (unread e27adeec121b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::NoblePurpose
    .abilities(&[Ability::triggered(&Trigger::deals_in_all(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Carried,
    })])
    .card();
