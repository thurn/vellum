// Generated from the card store by `just card header`: notes go below the end marker.
//! Roc Hatchling {R}
//! Creature — Bird, 0/1
//!
//! This creature enters with four shell counters on it.
//! At the beginning of your upkeep, remove a shell counter from this creature.
//! As long as this creature has no shell counters on it, it gets +3/+2 and has flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HATCHED: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Shell),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::RocHatchling
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shell,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&remove_counters(this(), CounterKind::Shell, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(HATCHED),
            modifications: &[
                Modification::ModifyPt(3, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
