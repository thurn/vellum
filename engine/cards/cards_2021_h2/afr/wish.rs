// Generated from the card store by `just card header`: notes go below the end marker.
//! Wish {2}{R}
//! Sorcery
//!
//! You may play a card you own from outside the game this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wish
    .abilities(&[Ability::spell().effect(&Effect::Bring(Bring::PlayFromOutsideThisTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WISH: &str = Card::Wish;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[WISH])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Tundra,
                Card::Tundra,
                Card::Tundra,
                Card::Tundra,
                Card::Tundra,
            ],
        )
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("cast one card from outside the game and no other")
            .sideboard(P0, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(WISH),
                Resolve,
                ME.deciding(DecisionKind::Priority, 3),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.deciding(DecisionKind::Priority, 1),
            ]),
        BASE.titled("play a land from outside the game as the turn's land")
            .sideboard(P0, &[Card::Forest])
            .hand(P0, &[WISH, Card::Swamp])
            .actions(&[
                ME.casts(WISH),
                Resolve,
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                // The turn's land play is used.
                advance_to(2, TurnStep::Upkeep),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        BASE.titled("the permission ends with the turn, and the card can be wished for again")
            .sideboard(P0, &[Prop::Vanilla])
            .hand(P0, &[WISH, WISH])
            .actions(&[
                ME.casts(WISH),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                advance_to(3, TurnStep::PrecombatMain),
                ME.deciding(DecisionKind::Priority, 3),
                ME.casts(WISH),
                Resolve,
                ME.has(Zone::Graveyard, WISH, 2),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        BASE.titled("two Wishes in a turn let you play two cards")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                ],
            )
            .hand(P0, &[WISH, WISH])
            .sideboard(P0, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(WISH),
                Resolve,
                ME.casts(WISH),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 2),
                ME.has(Zone::Graveyard, WISH, 2),
            ]),
    ];
}
