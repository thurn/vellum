// Generated from the card store by `just card header`: notes go below the end marker.
//! Reach for the Sky {3}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +3/+2 and has reach.
//! When this Aura is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReachForTheSky
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
