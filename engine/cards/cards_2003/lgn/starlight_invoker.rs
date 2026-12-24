// Generated from the card store by `just card header`: notes go below the end marker.
//! Starlight Invoker {1}{W}
//! Creature — Human Cleric Mutant, 1/3
//!
//! {7}{W}: You gain 5 life.
// End of the generated card header.
// Provisional (unread 4c9a17e90ee0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarlightInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{W}"))).effect(&gain_life(you(), 5))])
    .card();
