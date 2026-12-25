// Generated from the card store by `just card header`: notes go below the end marker.
//! Rope {G}
//! Artifact — Clue Equipment
//!
//! Equipped creature gets +1/+2, has reach, and can't be blocked by more than one creature.
//! {2}, Sacrifice this Equipment: Draw a card.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rope
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::rule_change(&blocked_by(Objects::AttachedTo, BlockedBy::AtMost(1))),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
