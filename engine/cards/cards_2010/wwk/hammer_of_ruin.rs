// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer of Ruin {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature deals combat damage to a player, you may destroy target Equipment
//! that player controls.
//! Equip {2}
// End of the generated card header.
// Provisional (unread ae71611bba1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::HammerOfRuin
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Equipment))
                .that_player_controls(),
        )
        .effect(&may(you(), &destroy(target()))),
        Ability::equip(mana("{2}")),
    ])
    .card();
