// Generated from the card store by `just card header`: notes go below the end marker.
//! Collision of Realms {6}{R}
//! Sorcery
//!
//! Each player shuffles all creatures they own into their library. Each player who shuffled a
//! nontoken creature into their library this way reveals cards from the top of their library until
//! they reveal a creature card, then puts that card onto the battlefield and the rest on the bottom
//! of their library in a random order.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollisionOfRealms
    .abilities(&[Ability::spell().effect(&shuffle_then_reveal_one(
        &Filter::Types(Types::CREATURE),
        creature(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::CollisionOfRealms;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Only a player whose nontoken creature left reveals: the third seat had none.
        Scenario::new("Collision of Realms reveals only for players who shuffled a creature")
            .seats(3)
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[BEAR, BEAR])
            .library(P1, &[Card::Forest, BEAR, BEAR])
            .library(P2, &[BEAR])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.controls(BEAR, 1),
                THEM.has_cards(Zone::Library, 4),
                Player(P2).controls(BEAR, 0),
                Player(P2).has_cards(Zone::Library, 1),
            ]),
    ];
}
