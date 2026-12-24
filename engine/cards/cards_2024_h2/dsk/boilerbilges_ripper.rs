// Generated from the card store by `just card header`: notes go below the end marker.
//! Boilerbilges Ripper {4}{R}
//! Creature — Human Assassin, 4/4
//!
//! When this creature enters, you may sacrifice another creature or enchantment. When you do, this
//! creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilerbilgesRipper
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                ),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
