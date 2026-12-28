// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael's Technique {4}{R}{R}
//! Instant
//!
//! Sneak {2}{R} (You may cast this spell for {2}{R} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Each player may discard their hand and draw seven cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaphaelsTechnique
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &may(
            that_player(),
            &sequence(&[
                discard_cards(hand_of(&that_player())),
                draw(that_player(), 7),
            ]),
        ),
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{2}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TECHNIQUE: &str = Card::RaphaelsTechnique;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Raphael's Technique lets each player keep or replace their hand")
                .battlefield(P0, &[Card::Mountain; 6])
                .hand(P0, &[TECHNIQUE])
                .hand(P1, &[Card::Island])
                .library(P0, &[Card::Forest; 8])
                .library(P1, &[Card::Plains; 8])
                .actions(&[
                    ME.casts(TECHNIQUE),
                    Resolve,
                    // A player with an empty hand may still take the offer.
                    ME.yes(),
                    THEM.no(),
                    ME.has(Zone::Hand, Card::Forest, 7),
                    THEM.has(Zone::Hand, Card::Island, 1),
                    THEM.has_cards(Zone::Hand, 1),
                ]),
        ];
}
