// Generated from the card store by `just card header`: notes go below the end marker.
//! Alaborn Cavalier {2}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, you may tap target creature.
// End of the generated card header.
// Provisional (unread 64d92db8893d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlabornCavalier
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
