// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven Wings {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0, has flying, and is a Bird in addition to its other types.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 536f4700f39c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenWings
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Bird),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
