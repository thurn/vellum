// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfcraft Mechan {3}{U}
//! Artifact Creature — Robot Artificer, 3/4
//!
//! When this creature enters, you may sacrifice an artifact. When you do, put a +1/+1 counter on
//! target creature and draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelfcraftMechan
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ])),
    ])
    .card();
