// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimo, Civilization's End {4}{B}{B}
//! Legendary Artifact Creature — Robot Villain, 6/5
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When Ultimo enters, each opponent sacrifices a creature of their choice.
//! {2}{B}, Discard this card: Each opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 439e65d2c82a, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimoCivilizationsEnd
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&sacrifice_chosen(
                each_opponent(),
                Filter::Types(Types::CREATURE),
                1,
            )),
    ])
    .card();
