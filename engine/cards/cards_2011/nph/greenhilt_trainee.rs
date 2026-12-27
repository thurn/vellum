// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenhilt Trainee {3}{G}
//! Creature — Elf Warrior, 2/3
//!
//! {T}: Target creature gets +4/+4 until end of turn. Activate only if this creature's power is 4
//! or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenhiltTrainee
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Is(this(), power_at_least(4)))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
