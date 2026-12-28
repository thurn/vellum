// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Hierarch {2}{G}{W}
//! Creature — Elephant Cleric, 4/4
//!
//! When this creature enters, you gain 4 life.
//! {G}{W}, Sacrifice this creature: Regenerate each creature you control.
// End of the generated card header.
// Provisional (unread 7294f1a6dd6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonHierarch
    .abilities(&[
        when_enters(&gain_life(you(), 4)),
        Ability::activated(Cost::of(mana("{G}{W}"), &[CostPart::SACRIFICE])).effect(&regenerate(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
