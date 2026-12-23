// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharaoh Rama-Tut {4}{U}
//! Legendary Creature — Human Noble Villain, 4/4
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Whenever you cast a noncreature spell, Pharaoh Rama-Tut connives. (Draw a card, then discard a
//! card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 2d709309ebb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharaohRamaTut
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&connives(this())),
    ])
    .card();
