// Generated from the card store by `just card header`: notes go below the end marker.
//! The Great Aurora {6}{G}{G}{G}
//! Sorcery
//!
//! Each player shuffles all cards from their hand and all permanents they own into their library,
//! then draws that many cards. Each player may put any number of land cards from their hand onto
//! the battlefield. Exile The Great Aurora.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HAND_AND_PERMANENTS: Objects = Objects::And(
    &cards_in(Zone::Hand, &each_player(), Filter::Any),
    &permanents(Filter::Any),
);

pub static CARD: CardDef = Printed::TheGreatAurora
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ShuffleTogether {
            players: each_player(),
            cards: HAND_AND_PERMANENTS,
        },
        for_each_player(
            each_player(),
            &Effect::Draw {
                player: that_player(),
                count: Amount::ShuffledFor(that_player()),
            },
        ),
        for_each_player(
            each_player(),
            &may_choose_hidden(
                that_player(),
                cards_in(Zone::Hand, &that_player(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Choose)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
