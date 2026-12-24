// Generated from the card store by `just card header`: notes go below the end marker.
//! Shiv's Embrace {2}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying.
//! {R}: Enchanted creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread ce1f0f6b9c39, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivsEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
