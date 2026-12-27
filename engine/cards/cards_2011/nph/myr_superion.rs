// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Superion {2}
//! Artifact Creature — Myr, 5/6
//!
//! Spend only mana produced by creatures to cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrSuperion
    .abilities(&[Ability::spend_only_mana_from(Types::CREATURE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Myr Superion can be cast with mana produced by creatures")
                .interaction(&[Card::LlanowarElves])
                .battlefield(P0, &[Card::LlanowarElves, Card::LlanowarElves])
                .hand(P0, &[Card::MyrSuperion])
                .actions(&[
                    ME.casts(Card::MyrSuperion),
                    Resolve,
                    ME.controls(Card::MyrSuperion, 1),
                ]),
        ];
}
