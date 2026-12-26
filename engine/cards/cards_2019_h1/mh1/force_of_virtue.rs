// Generated from the card store by `just card header`: notes go below the end marker.
//! Force of Virtue {2}{W}{W}
//! Enchantment
//!
//! If it's not your turn, you may exile a white card from your hand rather than pay this spell's
//! mana cost.
//! Flash
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceOfVirtue
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature_you_control()),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .casting(&[CastingOption::alternative_if(
        &Condition::Not(&Condition::TurnOf(Players::You)),
        ManaCost::NONE,
        &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::WHITE),
        )],
    )])
    .card();
