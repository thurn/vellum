// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaking Wave {2}{U}{U}
//! Sorcery
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it. (You may cast it
//! any time you could cast an instant.)
//! Simultaneously untap all tapped creatures and tap all untapped creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakingWave
    .casting(&[CastingOption::AdditionalForFlash {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&Effect::SwapTapped(permanents(creature())))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Breaking Wave untaps the tapped creatures and taps the others")
                .interaction(&[Card::LlanowarElves])
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .permanents(P0, &[Permanent::new(Card::LlanowarElves)])
                .permanents(P1, &[Permanent::new(Card::GrizzlyBears).tapped()])
                .hand(P0, &[Card::BreakingWave])
                .actions(&[
                    ME.casts(Card::BreakingWave),
                    Resolve,
                    ME.tapped(Card::LlanowarElves, 1),
                    THEM.tapped(Card::GrizzlyBears, 0),
                ]),
        ];
}
