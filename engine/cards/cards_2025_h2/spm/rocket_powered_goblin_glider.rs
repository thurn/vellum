// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocket-Powered Goblin Glider {3}
//! Artifact — Equipment
//!
//! When this Equipment enters, if it was cast from your graveyard, attach it to target creature you
//! control.
//! Equipped creature gets +2/+0 and has flying and haste.
//! Equip {2}
//! Mayhem {2}
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RocketPoweredGoblinGlider
    .abilities(&[
        when_enters(&attach(this(), target()))
            .target(&TargetSpec::permanent(creature_you_control()))
            .only_if(&Condition::CastFrom(Objects::This, Zone::Graveyard)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{2}"))])
    .card();
