// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich's Mirror {5}
//! Artifact
//!
//! If you would lose the game, instead shuffle your hand, your graveyard, and all permanents you
//! own into your library, then draw seven cards and your life total becomes 20.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LichsMirror
    .abilities(&[
        Ability::replacing(&Replacement::IF_YOU_WOULD_LOSE).effect(&sequence(&[
            Effect::ShuffleTogether {
                players: you(),
                cards: Objects::And(
                    &Objects::And(
                        &cards_in(Zone::Hand, &Players::You, Filter::Any),
                        &cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                    ),
                    &permanents(Filter::Owned(&Players::You)),
                ),
            },
            draw(you(), 7),
            set_life(you(), Amount::Fixed(20)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
