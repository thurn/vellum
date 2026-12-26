// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Scrutiny {X}{U}{U}
//! Sorcery
//!
//! You may cast this spell as though it had flash if X is 3 or less.
//! Draw X cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X_IS_AT_MOST_THREE: Condition =
    Condition::Compare(Amount::X, Comparison::AtMost, Amount::Fixed(3));

pub static CARD: CardDef = Printed::SilverScrutiny
    .flash_if(&X_IS_AT_MOST_THREE)
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: Players::You,
        count: Amount::X,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Silver Scrutiny with X at 3 is cast in response")
                .interaction(&[Card::LlanowarElves])
                .hand(P0, &[Card::SilverScrutiny, Card::LlanowarElves])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .actions(&[
                    ME.casts(Card::LlanowarElves),
                    ME.casts(Card::SilverScrutiny),
                    ME.x(3),
                    Resolve,
                    ME.has_cards(Zone::Hand, 3),
                    Resolve,
                ]),
        ];
}
