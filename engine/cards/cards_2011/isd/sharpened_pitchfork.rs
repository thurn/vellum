// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharpened Pitchfork {2}
//! Artifact — Equipment
//!
//! Equipped creature has first strike.
//! As long as equipped creature is a Human, it gets +1/+1.
//! Equip {1}
// End of the generated card header.
// Provisional (unread ca6bff9aa91a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharpenedPitchfork
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Human),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
