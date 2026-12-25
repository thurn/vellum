// Generated from the card store by `just card header`: notes go below the end marker.
//! Koskun Falls {2}{B}{B}
//! World Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you tap an untapped creature
//! you control.
//! Creatures can't attack you unless their controller pays {2} for each creature they control
//! that's attacking you.
// End of the generated card header.
// Provisional (unread 1e72b45d7965, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::KoskunFalls
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    other: false,
                    measure: Measure::Count(1),
                },
            )]),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCost(ManaCost::generic(2)),
            when: When::AsUsual,
        }),
    ])
    .card();
