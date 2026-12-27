// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver-Inlaid Dagger {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! As long as equipped creature is a Human, it gets an additional +1/+0.
//! Equip {2}
// End of the generated card header.
// Provisional (unread b8b6e1f80ee3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverInlaidDagger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Human),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
