// Generated from the card store by `just card header`: notes go below the end marker.
//! Geometric Nexus {2}
//! Artifact
//!
//! Whenever a player casts an instant or sorcery spell, put a number of charge counters on this
//! artifact equal to that spell's mana value.
//! {6}, {T}, Remove all charge counters from this artifact: Create a 0/0 green and blue Fractal
//! creature token. Put X +1/+1 counters on it, where X is the number of charge counters removed
//! this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::GeometricNexus
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), instant_or_sorcery())).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Charge,
                count: Amount::ManaValue(Objects::TriggeredOn),
            },
        ),
        Ability::activated(Cost::of(
            mana("{6}"),
            &[CostPart::TAP, CostPart::remove_all(CounterKind::Charge)],
        ))
        .where_x()
        .effect(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Paid(PaidAmount::CountersPaid),
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEXUS: &str = Card::GeometricNexus;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the removed charge counters become the Fractal's +1/+1 counters")
            .permanents(
                P0,
                &[Permanent::new(NEXUS).counters(CounterKind::Charge, 3)],
            )
            .battlefield(P0, &[ISLAND; 6])
            .actions(&[
                ME.activates(NEXUS, 1),
                ME.counters(NEXUS, CounterKind::Charge, 0),
                Resolve,
                ME.token_pt("Fractal Token", 3, 3),
            ]),
        Scenario::new("each player's instant adds its mana value to the counters already there")
            .permanents(
                P0,
                &[Permanent::new(NEXUS).counters(CounterKind::Charge, 1)],
            )
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[ISLAND; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.counters(NEXUS, CounterKind::Charge, 4),
            ]),
    ];
}
