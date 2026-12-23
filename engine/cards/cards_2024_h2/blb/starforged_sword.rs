// Generated from the card store by `just card header`: notes go below the end marker.
//! Starforged Sword {4}
//! Artifact — Equipment
//!
//! Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, when
//! it enters, they create a tapped 1/1 blue Fish creature token.)
//! When this Equipment enters, if the gift was promised, attach this Equipment to target creature
//! you control.
//! Equipped creature gets +3/+3 and loses flying.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, GIFT_A_TAPPED_FISH};

pub static CARD: CardDef = Printed::StarforgedSword
    .abilities(&[
        Ability::gift_enters(&GIFT_A_TAPPED_FISH),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Gift))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FISH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
