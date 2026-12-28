// Generated from the card store by `just card header`: notes go below the end marker.
//! War Elemental {R}{R}{R}
//! Creature — Elemental, 1/1
//!
//! When this creature enters, sacrifice it unless an opponent was dealt damage this turn.
//! Whenever an opponent is dealt damage, put that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarElemental
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .effect(&if_then(
                Condition::Not(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::DealtDamage, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
                )),
                &sacrifice(this()),
            )),
        Ability::triggered(&Trigger::player_dealt_damage(Players::EachOpponent, false)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
