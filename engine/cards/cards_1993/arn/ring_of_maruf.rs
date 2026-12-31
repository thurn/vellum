// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Ma'rûf {5}
//! Artifact
//!
//! {5}, {T}, Exile this artifact: The next time you would draw a card this turn, instead put a card
//! you own from outside the game into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfMaruf
    .abilities(&[Ability::activated(Cost::of(
        mana("{5}"),
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .effect(&replace_next_draw(you(), &put_from_outside_into_hand()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RING: &str = Card::RingOfMaruf;
    const RECALL: &str = Card::AncestralRecall;
    const ME_AFTER: Scenario = Scenario::new("")
        .interaction(&[RECALL])
        .battlefield(
            P0,
            &[
                RING,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[RECALL])
        .library(P0, &[Card::Island; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        ME_AFTER
            .titled("The next draw takes the one card outside the game without a question")
            .sideboard(P0, &[Card::Mountain])
            .actions(&[
                ME.activates(RING, 0),
                Resolve,
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.has_cards(Zone::Hand, 3),
                ME.has_cards(Zone::Library, 1),
            ]),
        ME_AFTER
            .titled("With two cards outside the game the player chooses one and must take it")
            .sideboard(P0, &[Card::Mountain, Card::Forest])
            .actions(&[
                ME.activates(RING, 0),
                Resolve,
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.answers(
                    DecisionKind::ChooseObject,
                    Pick::Card { card: Card::Forest },
                ),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Mountain, 0),
                ME.has_cards(Zone::Hand, 3),
            ]),
        ME_AFTER
            .titled("With nothing outside the game the draw is still replaced")
            .actions(&[
                ME.activates(RING, 0),
                Resolve,
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
