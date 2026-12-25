// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring Splasher {1}{U}
//! Creature — Frog Beast, 2/1
//!
//! Whenever this creature attacks, target creature defending player controls gets -3/-0 until end
//! of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringSplasher
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
