// Generated from the card store by `just card header`: notes go below the end marker.
//! Long-Lost Lances {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! During your turn, creatures you control that are equipped have first strike and vigilance.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongLostLances
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours(), Filter::Equipped])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
