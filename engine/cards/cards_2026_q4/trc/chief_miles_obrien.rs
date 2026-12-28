// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Miles O'Brien {2}{U}
//! Legendary Creature — Human Artificer, 2/4
//!
//! Seek out — Whenever you draw your second card each turn, double the number of each kind of
//! counter on target artifact or creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChiefMilesObrien
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                yours(),
            ])))
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card();
