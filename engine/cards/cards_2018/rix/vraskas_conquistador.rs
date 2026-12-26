// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Conquistador {1}{B}
//! Creature — Vampire Soldier, 2/1
//!
//! Whenever this creature attacks or blocks, if you control a Vraska planeswalker, target opponent
//! loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const WITH_VRASKA: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Subtype(Subtype::Vraska),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
        ]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::VraskasConquistador
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) })
            .only_if(&WITH_VRASKA)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                gain_life(you(), 2),
            ])),
    ])
    .card();
