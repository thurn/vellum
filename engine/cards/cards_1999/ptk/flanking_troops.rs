// Generated from the card store by `just card header`: notes go below the end marker.
//! Flanking Troops {2}{W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature attacks, you may tap target creature.
// End of the generated card header.
// Provisional (unread 3ceee9f9aa7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlankingTroops
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
