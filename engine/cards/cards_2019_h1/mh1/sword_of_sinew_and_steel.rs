// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Sinew and Steel {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from black and from red.
//! Whenever equipped creature deals combat damage to a player, destroy up to one target
//! planeswalker and up to one target artifact.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 0aa52a9f3f10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfSinewAndSteel
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::BLACK)),
                Modification::AddProtection(Protection::Colors(Colors::RED)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::PLANESWALKER)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
        ])
        .effect(&destroy(Objects::And(&target(), &nth_target(1)))),
        Ability::equip(mana("{2}")),
    ])
    .card();
