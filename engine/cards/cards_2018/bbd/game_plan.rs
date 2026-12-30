// Generated from the card store by `just card header`: notes go below the end marker.
//! Game Plan {5}{U}
//! Sorcery
//!
//! Assist (Another player can pay up to {5} of this spell's cost.)
//! Each player shuffles their hand and graveyard into their library, then draws seven cards. Exile
//! Game Plan.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GamePlan
    .casting(&[CastingOption::Assist])
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle_into(
            each_player(),
            Objects::CardsIn {
                players: &each_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        draw(each_player(), 7),
        exile(this()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLAN: &str = Card::GamePlan;
    const SEVEN: &[&str] = &[Card::Island; 7];

    /// Both players have seven cards to draw, and three Islands each to pay with.
    const SHARED: Scenario = Scenario::new("Game Plan")
        .hand(P0, &[PLAN, Prop::Vanilla])
        .graveyard(P1, &[Prop::Flier])
        .library(P0, SEVEN)
        .library(P1, SEVEN)
        .battlefield(P0, &[Card::Island; 3])
        .battlefield(P1, &[Card::Island; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        SHARED
            .titled("An opponent pays three of Game Plan's mana, and each player draws seven")
            .actions(&[
                ME.casts(PLAN),
                THEM.chooses_number(3),
                ME.tapped(Card::Island, 3),
                THEM.tapped(Card::Island, 3),
                Resolve,
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 7),
                THEM.has(Zone::Graveyard, Prop::Flier, 0),
                ME.has(Zone::Exile, PLAN, 1),
            ]),
        SHARED
            .titled("Too little help returns Game Plan to its owner's hand with nothing tapped")
            .actions(&[
                ME.casts(PLAN),
                THEM.chooses_number(2),
                stack(0),
                ME.has(Zone::Hand, PLAN, 1),
                ME.tapped(Card::Island, 0),
                THEM.tapped(Card::Island, 0),
                ME.passes(),
            ]),
    ];
}
