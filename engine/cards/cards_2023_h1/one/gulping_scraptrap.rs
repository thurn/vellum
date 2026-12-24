// Generated from the card store by `just card header`: notes go below the end marker.
//! Gulping Scraptrap {4}{B}
//! Creature — Phyrexian Horror, 4/4
//!
//! When this creature enters or dies, proliferate. (Choose any number of permanents and/or players,
//! then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 1de92d516725: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = Effect::Proliferate;

pub static CARD: CardDef = Printed::GulpingScraptrap
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
