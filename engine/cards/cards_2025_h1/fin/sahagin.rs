// Generated from the card store by `just card header`: notes go below the end marker.
//! Sahagin {1}{U}
//! Creature — Merfolk Warrior, 1/3
//!
//! Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1
//! counter on this creature and it can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::Sahagin
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&FOUR_MANA)
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
