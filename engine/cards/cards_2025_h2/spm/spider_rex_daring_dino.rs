// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Rex, Daring Dino {4}{G}{G}
//! Legendary Creature — Spider Dinosaur Hero, 6/6
//!
//! Reach, trample
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderRexDaringDino
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
