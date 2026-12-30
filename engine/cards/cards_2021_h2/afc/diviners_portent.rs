// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner's Portent {X}{U}{U}{U}
//! Instant
//!
//! Roll a d20 and add the number of cards in your hand.
//! 1—14 | Draw X cards.
//! 15+ | Scry X, then draw X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PORTENT: &str = Card::DivinersPortent;
    const ISLANDS: &[&str] = &[Card::Island; 5];
    const DEEP: &[&str] = &[Card::Island, Card::Swamp, Card::Forest, Card::Plains];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Diviner's Portent only draws at 14 with two cards in hand")
                .battlefield(P0, ISLANDS)
                .hand(P0, &[PORTENT, Card::Forest, Card::Swamp])
                .library(P0, DEEP)
                .rolls(&[12])
                .actions(&[
                    ME.casts(PORTENT),
                    ME.x(2),
                    Resolve,
                    ME.has_cards(Zone::Hand, 4),
                ]),
        ];
}
