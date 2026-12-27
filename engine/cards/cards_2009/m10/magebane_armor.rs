// Generated from the card store by `just card header`: notes go below the end marker.
//! Magebane Armor {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+4 and loses flying.
//! Prevent all noncombat damage that would be dealt to equipped creature.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::MagebaneArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 4),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                combat: Some(false),
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
