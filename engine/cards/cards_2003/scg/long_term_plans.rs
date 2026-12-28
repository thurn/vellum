// Generated from the card store by `just card header`: notes go below the end marker.
//! Long-Term Plans {2}{U}
//! Instant
//!
//! Search your library for a card, then shuffle and put that card third from the top.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongTermPlans
    .abilities(&[Ability::spell().effect(&sequence(&[
        // Shuffling forgets which card was found, so it waits on top until it is moved.
        search(you(), Filter::Any, Found::OnTopAfterShuffle),
        put_into_library(those(), LibraryPosition::FromTop(3)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLANS: &str = Card::LongTermPlans;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Long-Term Plans puts the card it found third from the top")
                .battlefield(P0, &[Card::Island; 3])
                .hand(P0, &[PLANS])
                .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::Vanilla])
                .actions(&[
                    ME.casts(PLANS),
                    Resolve,
                    ME.picks(Prop::Vanilla),
                    ME.library_top(&[Card::Swamp, Card::Swamp, Prop::Vanilla]),
                ]),
        ];
}
