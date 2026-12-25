// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Eliminator {3}{B}{B}
//! Creature — Gorgon Assassin, 3/3
//!
//! When this creature enters, you may sacrifice an artifact or creature. When you do, exile target
//! creature an opponent controls.
// End of the generated card header.
// Provisional (unread 231c13403ffe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityEliminator
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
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
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile(target())),
    ])
    .card();
