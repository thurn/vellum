// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Brownscale {1}{G}{G}
//! Creature — Lizard, 2/3
//!
//! When this card is put into your hand from your graveyard, you gain 2 life.
//! Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariBrownscale
    .abilities(&[
        Ability::triggered(&Trigger::RETURNED_FROM_GRAVEYARD_TO_HAND)
            .in_graveyard()
            .effect(&gain_life(you(), 2)),
        Ability::replacing(&Replacement::dredge(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BROWNSCALE: &str = Card::GolgariBrownscale;
    const RAISE_DEAD: &str = Card::RaiseDead;
    const CREMATE: &str = Card::Cremate;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("dredging Golgari Brownscale gains 2 life")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::Swamp, Card::Island, Card::Island])
            .hand(P0, &[Prop::FlashCreature])
            .graveyard(P0, &[BROWNSCALE])
            .library(P0, &[Card::Island, Card::Plains, Card::Island])
            .actions(&[
                ME.passes(),
                ME.picks_up_to(BROWNSCALE),
                ME.has(Zone::Hand, BROWNSCALE, 1),
                ME.has_cards(Zone::Graveyard, 2),
                Resolve,
                ME.life(22),
            ]),
        // The ruling: for any reason.
        Scenario::new("a spell that returns Golgari Brownscale to its owner's hand gains 2 life")
            .interaction(&[RAISE_DEAD])
            .battlefield(P0, &[Card::Swamp])
            .hand(P0, &[RAISE_DEAD])
            .graveyard(P0, &[BROWNSCALE])
            .actions(&[
                ME.casts(RAISE_DEAD),
                Resolve,
                ME.has(Zone::Hand, BROWNSCALE, 1),
                stack(1),
                Resolve,
                ME.life(22),
            ]),
        Scenario::new("Golgari Brownscale exiled from its graveyard gains no life")
            .interaction(&[CREMATE])
            .battlefield(P0, &[Card::Swamp])
            .hand(P0, &[CREMATE])
            .graveyard(P0, &[BROWNSCALE])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(CREMATE),
                Resolve,
                ME.has(Zone::Exile, BROWNSCALE, 1),
                stack(0),
                ME.life(20),
            ]),
    ];
}
