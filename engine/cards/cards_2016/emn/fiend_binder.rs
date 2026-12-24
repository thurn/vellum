// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiend Binder {3}{W}
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature attacks, tap target creature defending player controls.
// End of the generated card header.
// Provisional (unread 42671cd238c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendBinder
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::Tap(target()))])
    .card();
