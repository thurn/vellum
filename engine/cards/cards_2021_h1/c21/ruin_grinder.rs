// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Grinder {5}{R}
//! Artifact Creature — Construct, 7/4
//!
//! Menace
//! When this creature dies, each player may discard their hand and draw seven cards.
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinGrinder
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&for_each_player(
            each_player(),
            &may(
                that_player(),
                &sequence(&[
                    discard_cards(hand_of(&that_player())),
                    draw(that_player(), 7),
                ]),
            ),
        )),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("decline keeps hand while empty-hand acceptance draws seven")
                .interaction(&[Card::Murder])
                .battlefield(
                    P0,
                    &[Card::RuinGrinder, Card::Swamp, Card::Swamp, Card::Swamp],
                )
                .hand(P0, &[Card::Murder, Card::Island])
                .hand(P1, &[])
                .library(P0, &[Card::Plains; 8])
                .library(P1, &[Card::Forest; 8])
                .actions(&[
                    ME.casts(Card::Murder),
                    ME.no(),
                    THEM.yes(),
                    ME.has_cards(Zone::Hand, 1),
                    THEM.has_cards(Zone::Hand, 7),
                ]),
        ];
}
