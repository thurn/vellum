// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek's Hex {3}{B}
//! Sorcery
//!
//! Kaervek's Hex deals 1 damage to each nonblack creature and an additional 1 damage to each green
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaerveksHex
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (
                    Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Colors(Colors::BLACK)),
                    ]))),
                    Amount::Fixed(1),
                ),
                (
                    Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::GREEN),
                    ]))),
                    Amount::Fixed(1),
                ),
            ],
        })),
    ])
    .card();
