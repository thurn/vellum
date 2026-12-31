// Generated from the card store by `just card header`: notes go below the end marker.
//! Jandor's Ring {6}
//! Artifact
//!
//! {2}, {T}, Discard the last card you drew this turn: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JandorsRing
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::discard(Filter::LastCardDrawnThisTurn),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RING: &str = Card::JandorsRing;
    const RECALL: &str = Card::AncestralRecall;
    const ISLAND: &str = Card::Island;

    const DRAWS_THREE: Scenario = Scenario::new("draws three")
        .interaction(&[RECALL])
        .battlefield(P0, &[RING, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[RECALL, Prop::Vanilla])
        .library(
            P0,
            &[
                Prop::Instant,
                Prop::Sorcery,
                Card::Forest,
                Card::Swamp,
                ISLAND,
            ],
        );

    pub const SCENARIOS: &[Scenario] = &[
        DRAWS_THREE
            .titled("the last of three cards drawn is discarded for a card")
            .actions(&[
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.activates(RING, 0),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has(Zone::Hand, Prop::Sorcery, 1),
            ]),
        DRAWS_THREE
            .titled("once the last card drawn has left the hand no other card pays")
            .actions(&[
                ME.casts(RECALL),
                ME.targets_player(ME),
                Resolve,
                ME.can_activate(RING, true),
                ME.plays(Card::Forest),
                ME.can_activate(RING, false),
            ]),
        Scenario::new("with no card drawn this turn it can't be activated")
            .battlefield(P0, &[RING, ISLAND, ISLAND])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[ME.can_activate(RING, false)]),
    ];
}
