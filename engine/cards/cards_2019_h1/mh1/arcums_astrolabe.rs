// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcum's Astrolabe {S}
//! Snow Artifact
//!
//! ({S} can be paid with one mana from a snow source.)
//! When this artifact enters, draw a card.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcumsAstrolabe
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Arcum's Astrolabe is cast with a Snow-Covered Island and draws a card")
            .battlefield(P0, &[Card::SnowCoveredIsland])
            .hand(P0, &[Card::ArcumsAstrolabe])
            .library(P0, &[Card::Plains, Card::Forest])
            .actions(&[
                ME.casts(Card::ArcumsAstrolabe),
                Resolve,
                stack(1),
                Resolve,
                ME.controls(Card::ArcumsAstrolabe, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("Arcum's Astrolabe is not cast with an Island alone")
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[Card::ArcumsAstrolabe, Prop::Vanilla])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: Card::ArcumsAstrolabe,
                available: false,
            })]),
        Scenario::new("Arcum's Astrolabe turns an Island's mana into green mana")
            .battlefield(P0, &[Card::ArcumsAstrolabe, Card::Island, Card::Island])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                ME.tapped(Card::ArcumsAstrolabe, 1),
                ME.tapped(Card::Island, 2),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
