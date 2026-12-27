// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Death's Hold {3}{B}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Creatures enchanted player controls get -1/-1.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfDeathsHold
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::Enchanted),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .card();
