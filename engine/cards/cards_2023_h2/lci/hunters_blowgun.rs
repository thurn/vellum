// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Blowgun {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Equipped creature has deathtouch during your turn. Otherwise, it has reach.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersBlowgun
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&Condition::TurnOf(Players::You))),
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
