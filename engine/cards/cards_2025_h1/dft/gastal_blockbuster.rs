// Generated from the card store by `just card header`: notes go below the end marker.
//! Gastal Blockbuster {2}{R}
//! Creature — Human Berserker, 3/2
//!
//! When this creature enters, you may sacrifice a creature or Vehicle. When you do, destroy target
//! artifact an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GastalBlockbuster
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    1,
                ),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
