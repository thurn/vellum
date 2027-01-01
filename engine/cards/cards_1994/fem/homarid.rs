// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid {2}{U}
//! Creature — Homarid, 2/2
//!
//! This creature enters with a tide counter on it.
//! At the beginning of your upkeep, put a tide counter on this creature.
//! As long as there is exactly one tide counter on this creature, it gets -1/-1.
//! As long as there are exactly three tide counters on this creature, it gets +1/+1.
//! Whenever there are four or more tide counters on this creature, remove all tide counters from
//! it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TIDES: Amount = Amount::Counters(Objects::This, CounterKind::Tide);

pub static CARD: CardDef =
    Printed::Homarid
        .abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::Tide,
                &Amount::Fixed(1),
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Tide, 1)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    TIDES,
                    Comparison::Equal,
                    Amount::Fixed(1),
                )),
                modifications: &[Modification::ModifyPt(-1, -1)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    TIDES,
                    Comparison::Equal,
                    Amount::Fixed(3),
                )),
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::state(&Condition::Compare(
                TIDES,
                Comparison::AtLeast,
                Amount::Fixed(4),
            )))
            .effect(&Effect::Counters(CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::Tide),
                count: TIDES,
                up_to: false,
            })),
        ])
        .card();
