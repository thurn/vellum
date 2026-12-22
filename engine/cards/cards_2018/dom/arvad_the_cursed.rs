// Generated from the card store by `just card header`: notes go below the end marker.
//! Arvad the Cursed {3}{W}{B}
//! Legendary Creature — Vampire Knight, 3/3
//!
//! Deathtouch, lifelink
//! Other legendary creatures you control get +2/+2.
// End of the generated card header.
// Phase draft 39de91d32010: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArvadTheCursed
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
