// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirri the Cursed {2}{B}{B}
//! Legendary Creature — Vampire Cat, 3/2
//!
//! Flying, first strike, haste
//! Whenever Mirri deals combat damage to a creature, put a +1/+1 counter on Mirri.
// End of the generated card header.
// Provisional (unread c7f455b76f20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirriTheCursed
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIRRI: &str = Card::MirriTheCursed;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mirri gets a +1/+1 counter when she deals combat damage to a creature")
            .battlefield(P0, &[MIRRI])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MIRRI),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::FirstStrikeDamage),
                stack(1),
                Resolve,
                ME.counters(MIRRI, CounterKind::PlusOne, 1),
            ]),
        Scenario::new(
            "Mirri does not trigger when another creature deals combat damage to a creature",
        )
        .battlefield(P0, &[MIRRI, Prop::Vanilla])
        .battlefield(P1, &[Card::CrawWurm])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            THEM.chooses(DecisionKind::Blocker, Card::CrawWurm),
            advance_to(1, TurnStep::EndOfCombat),
            ME.counters(MIRRI, CounterKind::PlusOne, 0),
        ]),
    ];
}
