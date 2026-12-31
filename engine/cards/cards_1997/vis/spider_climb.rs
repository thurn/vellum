// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider Climb {G}
//! Enchantment — Aura
//!
//! You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
//! been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next
//! cleanup step.
//! Enchant creature
//! Enchanted creature gets +0/+3 and has reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderClimb
    .casting(&[CastingOption::FlashUntilCleanup])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 3),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
    ])
    .card();
