// Generated from the card store by `just card header`: notes go below the end marker.
//! Courier of Comestibles {1}{G}
//! Creature — Human Citizen, 1/2
//!
//! When this creature enters, you may search your library for a Food card, reveal it, put it into
//! your hand, then shuffle. If you don't put a card into your hand this way, create a Food token.
//! (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::CourierOfComestibles
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &search(you(), Filter::Subtype(Subtype::Food), Found::RevealToHand),
        ),
        if_then(
            Condition::Not(&if_you_do()),
            &create_tokens(you(), &FOOD, 1),
        ),
    ]))])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COURIER: &str = Card::CourierOfComestibles;
    const FOOD: &str = Card::Gingerbrute;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("declining the search creates a Food token")
            .interaction(&[FOOD])
            .hand(P0, &[COURIER])
            .battlefield(P0, &[FOREST, FOREST])
            .library(P0, &[FOOD])
            .actions(&[
                ME.casts(COURIER),
                Resolve,
                Resolve,
                ME.no(),
                ME.controls("Food Token", 1),
            ]),
        Scenario::new("a Food card found goes to hand and no token is created")
            .interaction(&[FOOD])
            .hand(P0, &[COURIER])
            .battlefield(P0, &[FOREST, FOREST])
            .library(P0, &[FOOD])
            .actions(&[
                ME.casts(COURIER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks_up_to(FOOD),
                ME.has(Zone::Hand, FOOD, 1),
                ME.controls("Food Token", 0),
            ]),
        Scenario::new("searching an empty library creates a Food token")
            .hand(P0, &[COURIER])
            .battlefield(P0, &[FOREST, FOREST])
            .library(P0, &[])
            .actions(&[
                ME.casts(COURIER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls("Food Token", 1),
            ]),
    ];
}
