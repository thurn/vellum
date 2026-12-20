// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Asp {4}{G}
//! Creature — Snake, 4/5
//!
//! Reach
//! {6}{G}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it
//! becomes monstrous.)
// End of the generated card header.
// Phase draft 704d56fca8fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NessianAsp
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{G}"))).effect(&monstrosity(4))])
    .card();
