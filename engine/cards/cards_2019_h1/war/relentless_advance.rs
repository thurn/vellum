// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Advance {3}{U}
//! Sorcery
//!
//! Amass Zombies 3. (Put three +1/+1 counters on an Army you control. It's also a Zombie. If you
//! don't control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread 0145a7c4d77c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessAdvance
    .abilities(&[Ability::spell().effect(&amass(crate::tokens::ZOMBIES, 3))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
