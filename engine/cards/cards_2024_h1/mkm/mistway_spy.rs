// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistway Spy {U}
//! Creature — Merfolk Detective, 1/1
//!
//! Flying
//! Disguise {1}{U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, until end of turn, whenever a creature you control deals
//! combat damage to a player, investigate.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::{Dealing, DealtTo, Subject};

/// "Until end of turn, whenever a creature you control deals combat damage to a player."
const YOUR_CREATURE_HITS: Trigger = Trigger::deals_damage(
    Subject::A(creature_you_control()),
    Dealing::Combat,
    DealtTo::Player,
)
.until(Duration::EndOfTurn);

pub static CARD: CardDef = Printed::MistwaySpy
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&grant_trigger(1)),
        Ability::triggered(&YOUR_CREATURE_HITS).effect(&investigate()),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{U}")))])
    .card()
    .creating(&[&CLUE]);
