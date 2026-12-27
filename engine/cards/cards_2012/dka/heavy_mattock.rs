// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavy Mattock {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! As long as equipped creature is a Human, it gets an additional +1/+1.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread f5c5fc4a1ab8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeavyMattock
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Human),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
