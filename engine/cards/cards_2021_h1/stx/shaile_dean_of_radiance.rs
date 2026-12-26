// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaile, Dean of Radiance {1}{W}
//! Legendary Creature — Bird Cleric, 1/1
//!
//! Flying, vigilance
//! {T}: Put a +1/+1 counter on each creature that entered the battlefield under your control this
//! turn.
//!
//! Embrose, Dean of Shadow {2}{B}{B}
//! Legendary Creature — Human Warlock, 4/4
//!
//! {T}: Put a +1/+1 counter on another target creature, then Embrose deals 2 damage to that
//! creature.
//! Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const COUNTERED_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        yours(),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::ShaileDeanOfRadiance,
    PrintedShape::ShaileDeanOfRadiance,
    &[
        Printed::ShaileDeanOfRadiance
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::activated(Cost::TAP).effect(&add_counters(
                permanents(Filter::All(&[creature(), Filter::EnteredUnderYouThisTurn])),
                CounterKind::PlusOne,
                1,
            ))]),
        Printed::EmbroseDeanOfShadow.abilities(&[
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::creature().other())
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                ])),
            Ability::triggered(&COUNTERED_CREATURE_DIES).effect(&draw(you(), 1)),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAILE: &str = Card::ShaileDeanOfRadiance;
    const OFFERING: &str = Card::HarmlessOffering;
    const THREATEN: &str = Card::ActOfTreason;

    pub const SCENARIOS: &[Scenario] = &[
        // The 2021-04-16 ruling: the creature gets the counter whoever controls it now.
        Scenario::new(
            "Shaile puts a counter on a creature that entered under your control and left it",
        )
        .at(2, P1, TurnStep::End)
        .interaction(&[OFFERING])
        .battlefield(
            P0,
            &[
                SHAILE,
                Card::Island,
                Card::Island,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Prop::Vanilla, OFFERING])
        .library(P0, &[Card::Swamp; 4])
        // The permanents of the setup entered before this turn.
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(Prop::Vanilla),
            Resolve,
            ME.casts(OFFERING),
            ME.targets(Prop::Vanilla),
            Resolve,
            THEM.controls(Prop::Vanilla, 1),
            ME.activates(SHAILE, 0),
            Resolve,
            THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ME.counters(SHAILE, CounterKind::PlusOne, 0),
        ]),
        Scenario::new(
            "Shaile puts no counter on a creature that entered under an opponent's control",
        )
        .at(2, P1, TurnStep::End)
        .interaction(&[THREATEN])
        .battlefield(
            P0,
            &[SHAILE, Card::Mountain, Card::Mountain, Card::Mountain],
        )
        .hand(P0, &[THREATEN])
        .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P1, &[Prop::FlashCreature])
        .library(P0, &[Card::Swamp; 4])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(Prop::FlashCreature),
            Resolve,
            ME.casts(THREATEN),
            ME.targets(Prop::FlashCreature),
            Resolve,
            ME.controls(Prop::FlashCreature, 1),
            ME.activates(SHAILE, 0),
            Resolve,
            ME.counters(Prop::FlashCreature, CounterKind::PlusOne, 0),
        ]),
    ];
}
