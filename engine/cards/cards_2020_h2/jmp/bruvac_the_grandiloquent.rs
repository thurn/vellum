// Generated from the card store by `just card header`: notes go below the end marker.
//! Bruvac the Grandiloquent {2}{U}
//! Legendary Creature — Human Advisor, 1/4
//!
//! If an opponent would mill one or more cards, they mill twice that many cards instead. (To mill a
//! card, a player puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BruvacTheGrandiloquent
    .abilities(&[Ability::replacing(&Replacement::multiplies_milling(
        Players::EachOpponent,
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::BruvacTheGrandiloquent;
    const CRYSTAL: &str = Card::TheWaterCrystal;
    const SCOUR: &str = Card::TomeScour;
    const MILLIKIN: &str = Card::Millikin;

    /// P0 controls Bruvac and The Water Crystal, which adds four, and P1 would mill five cards.
    const fn beside_the_crystal(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[CRYSTAL, SCOUR])
            .battlefield(P0, &[SELF, CRYSTAL, Card::Island])
            .hand(P0, &[SCOUR])
            .library(P1, &[Card::Forest; 20])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent mills twice as many cards, and Bruvac's controller doesn't")
            .interaction(&[SCOUR])
            .battlefield(P0, &[SELF, Card::Island, Card::Island])
            .hand(P0, &[SCOUR, SCOUR])
            .library(P0, &[Card::Forest; 20])
            .library(P1, &[Card::Forest; 20])
            .actions(&[
                ME.casts(SCOUR),
                ME.targets_player(THEM),
                Resolve,
                THEM.has_cards(Zone::Graveyard, 10),
                ME.casts(SCOUR),
                ME.targets_player(ME),
                Resolve,
                // Five cards and the two spells.
                ME.has_cards(Zone::Graveyard, 7),
            ]),
        beside_the_crystal("the opponent milling may have the cards doubled before four are added")
            .actions(&[
                ME.casts(SCOUR),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(SELF),
                THEM.has_cards(Zone::Graveyard, 14),
            ]),
        beside_the_crystal(
            "the opponent milling may have four cards added before they are doubled",
        )
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(CRYSTAL),
            THEM.has_cards(Zone::Graveyard, 18),
        ]),
        // A cost that mills is replaced too, here twice the one card and four more.
        Scenario::new("an opponent chooses the order for the card that a mana ability mills")
            .interaction(&[CRYSTAL, MILLIKIN])
            .battlefield(P0, &[MILLIKIN])
            .battlefield(P1, &[SELF, CRYSTAL])
            .library(P0, &[Card::Forest; 20])
            .actions(&[
                ME.activates(MILLIKIN, 0),
                ME.picks(SELF),
                ME.has_cards(Zone::Graveyard, 6),
            ]),
    ];
}
