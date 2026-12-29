// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Scavengers {2}{B}
//! Creature — Zombie, 3/1
//!
//! Exile the top creature card of your graveyard: Regenerate this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieScavengers
    .abilities(&[
        Ability::activated(Cost::part(&CostPart::exile_top_of_graveyard(
            Filter::Types(Types::CREATURE),
        )))
        .effect(&Effect::Regenerate(this())),
    ])
    .card();
