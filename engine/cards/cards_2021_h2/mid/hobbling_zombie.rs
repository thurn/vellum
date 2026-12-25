// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobbling Zombie {2}{B}
//! Creature — Zombie, 2/2
//!
//! Deathtouch
//! When this creature dies, create a 2/2 black Zombie creature token with decayed. (It can't block.
//! When it attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (unread f6ab340b493a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::HobblingZombie
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &ZOMBIE_DECAYED,
        1,
    ))])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
