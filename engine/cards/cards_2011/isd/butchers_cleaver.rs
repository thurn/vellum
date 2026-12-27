// Generated from the card store by `just card header`: notes go below the end marker.
//! Butcher's Cleaver {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0.
//! As long as equipped creature is a Human, it has lifelink.
//! Equip {3}
// End of the generated card header.
// Provisional (unread fa57e3c5ba4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ButchersCleaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Human),
            )),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
