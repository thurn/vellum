// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Treatment {G}
//! Instant
//!
//! Target creature you control gains hexproof until end of turn. Create a Royal Role token attached
//! to that creature. (If you control another Role on it, put that one into the graveyard. Enchanted
//! creature gets +1/+1 and has ward {1}.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ROYAL_ROLE, create_role};

pub static CARD: CardDef = Printed::RoyalTreatment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::Keyword(&create_role(&ROYAL_ROLE, target())),
        ]))])
    .card()
    .creating(&[&ROYAL_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
