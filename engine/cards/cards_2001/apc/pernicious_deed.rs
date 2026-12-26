// Generated from the card store by `just card header`: notes go below the end marker.
//! Pernicious Deed {1}{B}{G}
//! Enchantment
//!
//! {X}, Sacrifice this enchantment: Destroy each artifact, creature, and enchantment with mana
//! value X or less.
// End of the generated card header.
// Provisional (unread 5530ee24d04c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerniciousDeed
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::SACRIFICE])).effect(&destroy(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
                mana_value_at_most_x(),
            ])),
        )),
    ])
    .card();
