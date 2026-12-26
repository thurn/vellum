// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravager's Mace {1}{B}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +1/+0 for each creature in your party and has menace. (Your party
//! consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
//! Equip {2}{B}{R}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagersMace
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Party(Players::You),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{2}{B}{R}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
