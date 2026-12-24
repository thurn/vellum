// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant's Skewer {1}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! Whenever equipped creature deals combat damage to a creature, create a Food token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 9ba865f7f1e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::GiantsSkewer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&FOOD]);
