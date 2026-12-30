// Generated from the card store by `just card header`: notes go below the end marker.
//! Crescendo of War {3}{W}
//! Enchantment
//!
//! At the beginning of each upkeep, put a strife counter on this enchantment.
//! Attacking creatures get +1/+0 for each strife counter on this enchantment.
//! Blocking creatures you control get +1/+0 for each strife counter on this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrescendoOfWar
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&add_counters(this(), CounterKind::Strife, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Strife),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Blocking,
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Strife),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
