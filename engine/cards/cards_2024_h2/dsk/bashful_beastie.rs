// Generated from the card store by `just card header`: notes go below the end marker.
//! Bashful Beastie {4}{G}
//! Creature — Beast, 5/4
//!
//! When this creature dies, manifest dread. (Look at the top two cards of your library. Put one
//! onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face
//! up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Phase draft cdb098c599e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BashfulBeastie
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&manifest_dread(you()))])
    .card();
