// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin in Their Wake {1}{G}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Search your library for a basic land card and reveal it. You may put that card onto the
//! battlefield tapped if you control a land named Wastes. Otherwise, put that card into your hand.
//! Then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CONTROLS_WASTES: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
        Filter::Named("Wastes"),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::RuinInTheirWake
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Types(Types::LAND),
        ]),
        Found::MayEnterTappedIfElseHand(&CONTROLS_WASTES),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RUIN: &str = Card::RuinInTheirWake;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ruin in Their Wake puts a found basic land onto the battlefield tapped when controlling Wastes")
            .hand(P0, &[RUIN])
            .battlefield(P0, &[Card::Forest, Card::Wastes])
            .library(P0, &[Card::Mountain, Card::Island])
            .actions(&[
                ME.casts(RUIN),
                Resolve,
                ME.picks_up_to(Card::Mountain),
                ME.yes(),
                ME.controls(Card::Mountain, 1),
                ME.tapped(Card::Mountain, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Ruin in Their Wake puts a declined basic land into its owner's hand when controlling Wastes")
            .hand(P0, &[RUIN])
            .battlefield(P0, &[Card::Forest, Card::Wastes])
            .library(P0, &[Card::Mountain, Card::Island])
            .actions(&[
                ME.casts(RUIN),
                Resolve,
                ME.picks_up_to(Card::Mountain),
                ME.no(),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.controls(Card::Mountain, 0),
            ]),
        Scenario::new("Ruin in Their Wake puts a found Wastes into hand when not already controlling Wastes")
            .hand(P0, &[RUIN])
            .battlefield(P0, &[Card::Forest, Card::Plains])
            .library(P0, &[Card::Wastes, Card::Island])
            .actions(&[
                ME.casts(RUIN),
                Resolve,
                ME.picks_up_to(Card::Wastes),
                ME.has(Zone::Hand, Card::Wastes, 1),
                ME.controls(Card::Wastes, 0),
            ]),
        Scenario::new("Ruin in Their Wake allows failing to find")
            .hand(P0, &[RUIN])
            .battlefield(P0, &[Card::Forest, Card::Wastes])
            .library(P0, &[Card::Mountain, Card::Island])
            .actions(&[
                ME.casts(RUIN),
                Resolve,
                ME.done_picking(),
                ME.has_cards(Zone::Hand, 0),
                ME.controls(Card::Mountain, 0),
            ]),
    ];
}
