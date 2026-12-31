// Generated from the card store by `just card header`: notes go below the end marker.
//! Reveka, Wizard Savant {2}{U}{U}
//! Legendary Creature — Dwarf Wizard, 0/1
//!
//! {T}: Reveka deals 2 damage to any target and doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevekaWizardSavant
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipUntapOf {
                objects: this(),
                player: you(),
            })),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
