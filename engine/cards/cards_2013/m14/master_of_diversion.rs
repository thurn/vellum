// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Diversion {2}{W}
//! Creature — Human Scout, 2/2
//!
//! Whenever this creature attacks, tap target creature defending player controls.
// End of the generated card header.
// Provisional (unread c72959946830, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfDiversion
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::Tap(target()))])
    .card();
