// Generated from the card store by `just card header`: notes go below the end marker.
//! Torgaar, Famine Incarnate {6}{B}{B}
//! Legendary Creature — Avatar, 7/6
//!
//! As an additional cost to cast this spell, you may sacrifice any number of creatures. This spell
//! costs {2} less to cast for each creature sacrificed this way.
//! When Torgaar enters, up to one target player's life total becomes half their starting life
//! total, rounded down.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::TargetKind;

pub static CARD: CardDef = Printed::TorgaarFamineIncarnate
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::Player, Filter::Any))
        .effect(&set_life(
            target_player(),
            Amount::Half {
                of: &Amount::StartingLife(target_player()),
                round_up: false,
            },
        ))])
    .casting(&[CastingOption::ReducingSacrifice {
        filter: creature(),
        less: 2,
    }])
    .card();
