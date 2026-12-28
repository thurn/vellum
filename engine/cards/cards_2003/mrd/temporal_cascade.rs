// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Cascade {5}{U}{U}
//! Sorcery
//!
//! Choose one —
//! • Each player shuffles their hand and graveyard into their library.
//! • Each player draws seven cards.
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalCascade
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &shuffle_into(
                each_player(),
                Objects::CardsIn {
                    players: &each_player(),
                    zones: &[Zone::Hand, Zone::Graveyard],
                },
            ),
            &[],
        ),
        Mode::new(&draw(each_player(), 7), &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card();
