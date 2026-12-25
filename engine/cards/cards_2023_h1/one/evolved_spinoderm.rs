// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolved Spinoderm {2}{G}{G}
//! Creature — Phyrexian Beast, 5/5
//!
//! This creature enters with four oil counters on it.
//! This creature has trample as long as it has two or fewer oil counters on it. Otherwise, it has
//! hexproof.
//! At the beginning of your upkeep, remove an oil counter from this creature. Then if it has no oil
//! counters on it, sacrifice it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as it has two or fewer oil counters on it."
const TWO_OR_FEWER: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Oil),
    Comparison::AtMost,
    Amount::Fixed(2),
);

/// "Otherwise".
const OTHERWISE: Condition = Condition::Not(&TWO_OR_FEWER);

pub static CARD: CardDef = Printed::EvolvedSpinoderm
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(4),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(TWO_OR_FEWER),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(OTHERWISE),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            remove_counters(this(), CounterKind::Oil, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Oil),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &sacrifice(this()),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(3).joined(&[Join::StopThen]).refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::It),
        ]),
    ])
    .card();
