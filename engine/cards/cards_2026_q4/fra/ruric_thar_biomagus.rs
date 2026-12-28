// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruric Thar, Biomagus {4}{U}{U}
//! Legendary Creature — Ogre Crab Wizard, 4/6
//!
//! Flying
//! Prowess, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of
//! turn twice.)
//! Whenever Ruric Thar becomes the target of a spell or ability an opponent controls, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const TARGETED: Trigger = Trigger::of(TriggerEvent::BecomesTargetOfSpellOrAbility, Subject::This)
    .whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::RuricTharBiomagus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::prowess(),
        Ability::prowess(),
        Ability::triggered(&TARGETED).effect(&draw(you(), 1)),
    ])
    .card();
