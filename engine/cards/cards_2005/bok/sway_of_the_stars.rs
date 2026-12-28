// Generated from the card store by `just card header`: notes go below the end marker.
//! Sway of the Stars {8}{U}{U}
//! Sorcery
//!
//! Each player shuffles their hand, graveyard, and all permanents they own into their library, then
//! draws seven cards. Each player's life total becomes 7.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static EVERYTHING: Objects = Objects::And(
    &Objects::CardsIn {
        players: &each_player(),
        zones: &[Zone::Hand, Zone::Graveyard],
    },
    &permanents(Filter::Any),
);

pub static CARD: CardDef = Printed::SwayOfTheStars
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ShuffleTogether {
            players: each_player(),
            cards: EVERYTHING,
        },
        draw(each_player(), 7),
        set_life(each_player(), Amount::Fixed(7)),
    ]))])
    .card();
