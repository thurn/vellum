// Generated from the card store by `just card header`: notes go below the end marker.
//! Gifts Ungiven {3}{U}
//! Instant
//!
//! Search your library for up to four cards with different names and reveal them. Target opponent
//! chooses two of those cards. Put the chosen cards into your graveyard and the rest into your
//! hand. Then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftsUngiven
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Search {
            player: you(),
            filter: Filter::Any,
            count: Amount::Fixed(4),
            found: Found::DifferentNamesTargetSplitRestToHand { to_graveyard: 2 },
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// A search for different names may stop early, and the opponent's two are then all of them.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Gifts Ungiven that finds one card puts it into the graveyard")
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .hand(P0, &[Card::GiftsUngiven])
                .library(P0, &[Card::Forest, Card::Swamp, Card::Plains])
                .actions(&[
                    ME.casts(Card::GiftsUngiven),
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    ME.done_picking(),
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                    ME.has_cards(Zone::Hand, 0),
                ]),
        ];
}
