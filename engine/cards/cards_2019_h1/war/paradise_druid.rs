// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradise Druid {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! This creature has hexproof as long as it's untapped. (It can't be the target of spells or
//! abilities your opponents control.)
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 1c0724f6779a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadiseDruid
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
