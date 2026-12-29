// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Devourer {3}{B}
//! Creature — Dragon, 2/2
//!
//! Flash
//! Flying
//! This creature enters with a number of +1/+1 counters on it equal to the number of creatures that
//! died this turn.
//! When this creature dies, you draw X cards and you lose X life, where X is the number of +1/+1
//! counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneDevourer
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        )),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Counters(Objects::This, CounterKind::PlusOne),
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
                },
            ])),
    ])
    .wordings(&[Wording::of(1)
        .says_you()
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
