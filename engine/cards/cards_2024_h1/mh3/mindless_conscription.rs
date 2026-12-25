// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindless Conscription {2}{B}
//! Enchantment
//!
//! When this enchantment enters and whenever you draw your third card each turn, amass Zombies 3.
//! (Put three +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an
//! Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ZOMBIE_ARMY, ZOMBIES};

const THIRD_DRAW: Trigger = Trigger::draws_nth(Players::You, 3);
const ENTERS_OR_THIRD_DRAW: Trigger = Trigger::ENTERS.also(&THIRD_DRAW);

pub static CARD: CardDef = Printed::MindlessConscription
    .abilities(&[Ability::triggered(&ENTERS_OR_THIRD_DRAW).effect(&amass(ZOMBIES, 3))])
    .card()
    .creating(&[&ZOMBIE_ARMY]);
