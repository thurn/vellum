// Generated from the card store by `just card header`: notes go below the end marker.
//! Gulf Squid {3}{U}
//! Creature — Squid Beast, 2/2
//!
//! When this creature enters, tap all lands target player controls.
// End of the generated card header.
// Provisional (unread 5aa2311778b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GulfSquid
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&Effect::Tap(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::LAND),
        )))])
    .card();
