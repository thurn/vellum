// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Baloth {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Sacrifice a Beast: You gain 4 life.
// End of the generated card header.
// Provisional (unread b891527f6ee1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousBaloth
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Beast,
        ))]))
        .effect(&gain_life(you(), 4)),
    ])
    .card();
