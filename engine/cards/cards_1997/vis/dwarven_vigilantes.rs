// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Vigilantes {2}{R}
//! Creature — Dwarf, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may have it deal damage equal to its power
//! to target creature. If you do, this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenVigilantes
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &damage_from(
                    Objects::This,
                    &Recipients::Permanents(target()),
                    Amount::Power(Objects::This),
                ),
            ),
            if_then(
                Condition::Did,
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
