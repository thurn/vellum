// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Leucrocota {3}{G}
//! Creature — Beast, 2/4
//!
//! Vigilance
//! {6}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it
//! becomes monstrous.)
// End of the generated card header.
// Provisional (unread 7eabab3e6e7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousLeucrocota
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{G}"))).effect(&monstrosity(3))])
    .card();
