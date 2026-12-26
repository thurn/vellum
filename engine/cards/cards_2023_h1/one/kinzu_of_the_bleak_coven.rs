// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinzu of the Bleak Coven {4}{B}
//! Legendary Creature — Phyrexian Vampire, 5/4
//!
//! Flying
//! Whenever another nontoken creature you control dies, you may pay 2 life and exile it. If you do,
//! create a token that's a copy of that creature, except it's 1/1 and has toxic 1. (Players dealt
//! combat damage by it also get a poison counter.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinzuOfTheBleakCoven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Dies,
        vellum_card::Subject::Another(Filter::All(&[creature(), yours(), nontoken()])),
    ))
    .effect(&sequence(&[
        may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
        if_then(
            if_you_do(),
            &sequence(&[
                exile(Objects::TriggeredOnIn(Zone::Graveyard)),
                if_then(
                    if_you_do(),
                    &create_copy_except(you(), those(), ExceptIx::new(0)),
                ),
            ]),
        ),
    ]))])
    .grants(&[Ability::toxic(1)])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KINZU: &str = Card::KinzuOfTheBleakCoven;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // The Bear and its blocker kill each other, and the copy attacks on the next turn.
        Scenario::new("Kinzu of the Bleak Coven's token gives a poison counter")
            .battlefield(P0, &[KINZU, BEAR])
            .battlefield(P1, &[Prop::Flier])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.yes(),
                ME.life(18),
                ME.token_pt(BEAR, 1, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(19),
                THEM.player_counters(CounterKind::Poison, 1),
            ]),
    ];
}
