// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchful Naga {2}{G}
//! Creature — Snake Wizard, 2/2
//!
//! You may exert this creature as it attacks. When you do, draw a card. (An exerted creature won't
//! untap during your next untap step.)
// End of the generated card header.
// Phase draft b882a90cc5aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatchfulNaga
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
    ])
    .card();
