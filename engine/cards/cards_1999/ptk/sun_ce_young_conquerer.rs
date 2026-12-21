// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Ce, Young Conquerer {3}{U}{U}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! When Sun Ce enters, you may return target creature to its owner's hand.
// End of the generated card header.
// Phase draft a1537447b8cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunCeYoungConquerer
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
