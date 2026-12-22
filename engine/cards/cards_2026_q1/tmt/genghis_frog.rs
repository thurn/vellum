// Generated from the card store by `just card header`: notes go below the end marker.
//! Genghis Frog {G}{U}
//! Legendary Creature — Frog Mutant Rogue, 1/3
//!
//! Trample
//! Whenever Genghis Frog or another Mutant you control enters, create a Mutagen token. (It's an
//! artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate
//! only as a sorcery.")
// End of the generated card header.
// Phase draft 14be95c70dc5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::MUTAGEN;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Mutant),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GenghisFrog
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &MUTAGEN, 1))])
    .card()
    .creating(&[&MUTAGEN]);
