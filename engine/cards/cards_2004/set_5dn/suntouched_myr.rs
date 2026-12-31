// Generated from the card store by `just card header`: notes go below the end marker.
//! Suntouched Myr {3}
//! Artifact Creature — Myr, 0/0
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
// End of the generated card header.
// Provisional (unread ec957a1da233, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuntouchedMyr
    .abilities(&[Ability::sunburst()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MYR: &str = Card::SuntouchedMyr;
    const CLONE: &str = Card::Clone;

    pub const SCENARIOS: &[Scenario] = &[
        // The Clone counts the colors spent on it, two here, and not the three spent on the Myr.
        Scenario::new("a Clone of the Myr counts the colors spent on the Clone")
            .interaction(&[CLONE])
            .battlefield(P0, &[Card::Forest, Card::Mountain, Card::Plains])
            .hand(P0, &[MYR])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Swamp],
            )
            .hand(P1, &[CLONE])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(MYR),
                Resolve,
                ME.pt(MYR, 3, 3),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CLONE),
                Resolve,
                THEM.picks_up_to(MYR),
                THEM.counters(MYR, CounterKind::PlusOne, 2),
                THEM.pt(MYR, 2, 2),
            ]),
    ];
}
