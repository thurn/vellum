// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Grind {X}{U}{B}
//! Sorcery
//!
//! Each opponent reveals cards from the top of their library until they reveal X land cards, then
//! puts all cards revealed this way into their graveyard. X can't be 0.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindGrind
    .abilities(&[Ability::spell().x_not_zero().effect(&for_each_player(
        each_opponent(),
        &Effect::RevealUntilCounted {
            player: that_player(),
            filter: land(),
            count: Amount::X,
            then: &Revealed::new(PutTo::Graveyard, LibraryRest::Graveyard),
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRIND: &str = Card::MindGrind;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mind Grind mills each opponent until X lands are revealed")
                .seats(3)
                .hand(P0, &[GRIND])
                .battlefield(P0, &[ISLAND, SWAMP, SWAMP, SWAMP])
                .library(P1, &[BEARS, ISLAND, BEARS])
                .library(P2, &[SWAMP, BEARS])
                .actions(&[
                    ME.casts(GRIND),
                    ME.x(1),
                    Resolve,
                    THEM.has_cards(Zone::Graveyard, 2),
                    Player(P2).has_cards(Zone::Graveyard, 1),
                    ME.has_cards(Zone::Graveyard, 1),
                ]),
        ];
}
