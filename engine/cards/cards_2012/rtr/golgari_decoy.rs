// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Decoy {3}{G}
//! Creature — Elf Rogue, 2/2
//!
//! All creatures able to block this creature do so.
//! Scavenge {3}{G}{G} ({3}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1
//! counters equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariDecoy
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        }),
        Ability::scavenge(mana("{3}{G}{G}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
