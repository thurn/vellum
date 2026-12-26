// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain's Hook {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0, has menace, and is a Pirate in addition to its other creature
//! types.
//! Whenever this Equipment becomes unattached from a permanent, destroy that permanent.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainsHook
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::MENACE),
                Modification::AddSubtype(Subtype::Pirate),
            ],
        }),
        Ability::triggered(&Trigger::becomes_unattached(vellum_card::Subject::This))
            .effect(&destroy(Objects::TriggeredOn)),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
