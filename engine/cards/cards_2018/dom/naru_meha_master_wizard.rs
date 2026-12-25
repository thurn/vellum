// Generated from the card store by `just card header`: notes go below the end marker.
//! Naru Meha, Master Wizard {2}{U}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Flash
//! When Naru Meha enters, copy target instant or sorcery spell you control. You may choose new
//! targets for the copy.
//! Other Wizards you control get +1/+1.
// End of the generated card header.
// Provisional (unread ebeea9245976, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaruMehaMasterWizard
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Wizard),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
