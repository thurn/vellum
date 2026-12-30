// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner's Portent {X}{U}{U}{U}
//! Instant
//!
//! Roll a d20 and add the number of cards in your hand.
//! 1—14 | Draw X cards.
//! 15+ | Scry X, then draw X cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinersPortent
    .abilities(&[Ability::spell().effect(&Effect::roll_d_plus(
        20,
        Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        &[Effect::result_table(&[
            row(
                1,
                14,
                &[Effect::Draw {
                    player: Players::You,
                    count: Amount::X,
                }],
            ),
            row_up(
                15,
                &[
                    Effect::Scry {
                        player: you(),
                        count: Amount::X,
                    },
                    Effect::Draw {
                        player: Players::You,
                        count: Amount::X,
                    },
                ],
            ),
        ])],
    ))])
    .card();
