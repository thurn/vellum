// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Baloth {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Sacrifice a Beast: You gain 4 life.
// End of the generated card header.
// Phase draft b891527f6ee1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousBaloth
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Beast,
        ))]))
        .effect(&gain_life(you(), 4)),
    ])
    .card();
