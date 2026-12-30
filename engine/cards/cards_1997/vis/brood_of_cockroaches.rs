// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood of Cockroaches {1}{B}
//! Creature — Insect, 1/1
//!
//! When this creature is put into your graveyard from the battlefield, at the beginning of the next
//! end step, you lose 1 life and return this card to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroodOfCockroaches
    .abilities(&[
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
        )
        .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[lose_life(you(), 1), return_to_hand(carried_object())]),
        ),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0])
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Brood returns to your hand at the next end step and you lose 1 life")
            .battlefield(P0, &[Card::Mountain, Card::BroodOfCockroaches])
            .hand(P0, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BroodOfCockroaches),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, Card::BroodOfCockroaches, 1),
                ME.life(19),
                THEM.life(20),
            ]),
        Scenario::new("The opponent whose Brood died gets it back and loses the life")
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[Card::BroodOfCockroaches])
            .hand(P0, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BroodOfCockroaches),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.has(Zone::Hand, Card::BroodOfCockroaches, 1),
                THEM.life(19),
                ME.life(20),
            ]),
        Scenario::new("A Brood that has left the graveyard stays gone, but the life is still lost")
            .battlefield(
                P0,
                &[Card::Mountain, Card::TormodsCrypt, Card::BroodOfCockroaches],
            )
            .hand(P0, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt, Card::TormodsCrypt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::BroodOfCockroaches),
                Resolve,
                Resolve,
                ME.activates(Card::TormodsCrypt, 0),
                ME.targets_player(ME),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, Card::BroodOfCockroaches, 1),
                ME.has(Zone::Hand, Card::BroodOfCockroaches, 0),
                ME.life(19),
            ]),
    ];
}
