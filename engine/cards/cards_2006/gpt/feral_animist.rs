// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Animist {1}{R}{G}
//! Creature — Goblin Shaman, 2/1
//!
//! {3}: This creature gets +X/+0 until end of turn, where X is its power.
// End of the generated card header.
// Provisional (unread bc9dc82a29fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralAnimist
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
