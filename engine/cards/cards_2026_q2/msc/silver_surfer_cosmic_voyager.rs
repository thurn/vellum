// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Surfer, Cosmic Voyager {4}{U}{U}
//! Legendary Creature — Alien Hero, 5/5
//!
//! Flash
//! Flying
//! When Silver Surfer enters, exile any number of other target permanents you control. Return those
//! cards to the battlefield under their owner's control at the beginning of the next end step. If a
//! land enters this way, it enters tapped.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverSurferCosmicVoyager
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(u8::MAX, TargetKind::Permanent, Filter::Whose(&Players::You))
                    .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_with_lands_tapped(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SURFER: &str = Card::SilverSurferCosmicVoyager;
    const BASE: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::GrizzlyBears,
                Card::Plains,
            ],
        )
        .hand(P0, &[SURFER]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Silver Surfer: returning land enters tapped, creature untapped")
            .actions(&[
                ME.casts(SURFER),
                Resolve,
                Resolve,
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::Plains),
                ME.has(Zone::Exile, Card::GrizzlyBears, 1),
                ME.has(Zone::Exile, Card::Plains, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Battlefield, Card::GrizzlyBears, 1),
                ME.has(Zone::Battlefield, Card::Plains, 1),
                ME.tapped(Card::Plains, 1),
                ME.tapped(Card::GrizzlyBears, 0),
            ]),
        BASE.titled("Silver Surfer: zero targets exiles nothing")
            .actions(&[
                ME.casts(SURFER),
                Resolve,
                Resolve,
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 0 }),
                ME.has(Zone::Battlefield, SURFER, 1),
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}
