// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Fire and Ice {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from red and from blue.
//! Whenever equipped creature deals combat damage to a player, this Equipment deals 2 damage to any
//! target and you draw a card.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 3f72c8269964, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfFireAndIce
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::RED)),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(2), draw(you(), 1)])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();
