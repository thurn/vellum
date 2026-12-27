// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for Renewal {1}{G}
//! Enchantment
//!
//! Whenever a creature you control becomes tapped, you may put a quest counter on this enchantment.
//! As long as there are four or more quest counters on this enchantment, untap all creatures you
//! control during each other player's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BECOMES_TAPPED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTapped,
    vellum_card::Subject::A(creature_you_control()),
);

pub static CARD: CardDef = Printed::QuestForRenewal
    .abilities(&[
        Ability::triggered(&BECOMES_TAPPED)
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapDuringUntapStepOf {
                objects: permanents(creature_you_control()),
                players: Players::EachOpponent,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Quest),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
    ])
    .card();
