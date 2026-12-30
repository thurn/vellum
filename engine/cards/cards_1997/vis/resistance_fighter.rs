// Generated from the card store by `just card header`: notes go below the end marker.
//! Resistance Fighter {W}
//! Creature — Human Soldier, 1/1
//!
//! Sacrifice this creature: Prevent all combat damage target creature would deal this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResistanceFighter
    .abilities(&[Ability::activated(Cost::part(&CostPart::SACRIFICE))
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::All,
            None,
            PreventSide::By,
            true,
        ))])
    .card();
