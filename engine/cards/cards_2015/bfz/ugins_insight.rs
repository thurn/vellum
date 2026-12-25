// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin's Insight {3}{U}{U}
//! Sorcery
//!
//! Scry X, where X is the greatest mana value among permanents you control, then draw three cards.
// End of the generated card header.
// Provisional (unread 774f453fb58e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UginsInsight
    .abilities(&[Ability::spell()
        .where_x()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            Effect::Scry {
                player: you(),
                count: Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
            },
            draw(you(), 3),
        ]))])
    .card();
