// Generated from the card store by `just card header`: notes go below the end marker.
//! Bomat Courier {1}
//! Artifact Creature — Construct, 1/1
//!
//! Haste
//! Whenever this creature attacks, exile the top card of your library face down. (You can't look at
//! it.)
//! {R}, Discard your hand, Sacrifice this creature: Put all cards exiled with this creature into
//! their owners' hands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BomatCourier
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library(&you(), 1)),
        ))),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[CostPart::DiscardHand, CostPart::SACRIFICE],
        ))
        .effect(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COURIER: &str = Card::BomatCourier;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Couriers, one after the other: the second returns nothing that the first
        // exiled, so the first one's card stays exiled.
        Scenario::new("A second Bomat Courier returns none of the first one's cards")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[COURIER, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[COURIER, Card::LightningBolt])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COURIER),
                Resolve,
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.casts(Card::LightningBolt),
                ME.targets(COURIER),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(COURIER),
                Resolve,
                ME.activates(COURIER, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 0),
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.has(Zone::Graveyard, COURIER, 2),
            ]),
    ];
}
