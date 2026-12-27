// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Censer-Bearer {W}
//! Creature — Human Rebel Cleric, 1/1
//!
//! {W}, Sacrifice this creature: Prevent the next 1 damage that would be dealt to each creature you
//! control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiteCenserBearer
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE])).effect(
            &prevent_next_damage(
                Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                1,
            ),
        ),
    ])
    .card();
