// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter, the Mentor {1}{B}
//! Legendary Creature — Mutant Ninja Rat, 2/2
//!
//! Menace
//! Whenever Splinter or another nontoken creature you control leaves the battlefield, create a
//! Mutagen token.
//! Partner—Character select (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

const LEAVES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SplinterTheMentor
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&LEAVES).effect(&create_tokens(you(), &MUTAGEN, 1)),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select")),
    ])
    .card()
    .creating(&[&MUTAGEN]);
