// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemesis Mask {3}
//! Artifact — Equipment
//!
//! All creatures able to block equipped creature do so.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NemesisMask
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
