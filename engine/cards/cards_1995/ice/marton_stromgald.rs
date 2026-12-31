// Generated from the card store by `just card header`: notes go below the end marker.
//! Márton Stromgald {2}{R}{R}
//! Legendary Creature — Human Knight, 1/1
//!
//! Whenever Márton Stromgald attacks, other attacking creatures get +1/+1 until end of turn for
//! each attacking creature other than Márton Stromgald.
//! Whenever Márton Stromgald blocks, other blocking creatures get +1/+1 until end of turn for each
//! blocking creature other than Márton Stromgald.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartonStromgald
    .abilities(&[
        whenever_attacks(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ])))),
            )],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::BLOCKS).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Blocking,
            ]))),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Blocking,
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Blocking,
                ])))),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
