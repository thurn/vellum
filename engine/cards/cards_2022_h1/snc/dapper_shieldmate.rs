// Generated from the card store by `just card header`: notes go below the end marker.
//! Dapper Shieldmate {3}{W}
//! Creature — Human Soldier, 2/2
//!
//! This creature enters with a shield counter on it. (If it would be dealt damage or destroyed,
//! remove a shield counter from it instead.)
//! During your turn, this creature gets +2/+0.
// End of the generated card header.
// Phase draft 7723d1b6bdc6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DapperShieldmate
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();
