// Generated from the card store by `just card header`: notes go below the end marker.
//! Pardic Firecat {3}{R}
//! Creature — Elemental Cat, 2/3
//!
//! Haste
//! If this card is in a graveyard, effects from spells named Flame Burst count it as a card named
//! Flame Burst.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Flame Burst counts this card in a graveyard as one of its own.
static AS_FLAME_BURST: RuleChange = RuleChange::counted_as_named("Flame Burst");

pub static CARD: CardDef = Printed::PardicFirecat
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&AS_FLAME_BURST).in_graveyard()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAT: &str = Card::PardicFirecat;
    const BURST: &str = Card::FlameBurst;

    pub const SCENARIOS: &[Scenario] = &[
        // 2, and 1 for each Firecat, whoever's graveyard it is in.
        Scenario::new("Flame Burst counts a Pardic Firecat in each graveyard")
            .interaction(&[BURST])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .hand(P0, &[BURST])
            .graveyard(P0, &[CAT])
            .graveyard(P1, &[CAT])
            .actions(&[
                ME.casts(BURST),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
            ]),
    ];
}
