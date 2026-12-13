// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Doombot {U}
//! Artifact Creature — Robot Villain, 1/1
//!
//! Flying
//! Power-up — {5}{U}: Put three +1/+1 counters on this creature. (Activate each power-up ability
//! only once. Reduce the cost by its mana cost if it entered this turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialDoombot
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{U}")))
        .effect(&add_counters(this(), CounterKind::PlusOne, 3))
        .power_up()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOOMBOT: &str = Card::AerialDoombot;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 702.193a: the turn it entered, its {U} mana cost reduces the {5}{U} to {5}.
        Scenario::new("Aerial Doombot powers up for {5} the turn it entered")
            .battlefield(
                P0,
                &[DOOMBOT, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .actions(&[
                ME.activates(DOOMBOT, 0),
                Resolve,
                ME.counters(DOOMBOT, CounterKind::PlusOne, 3),
                ME.pt(DOOMBOT, 4, 4),
                ME.tapped(ISLAND, 5),
            ]),
    ];
}
