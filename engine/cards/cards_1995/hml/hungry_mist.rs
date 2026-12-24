// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Mist {2}{G}{G}
//! Creature — Elemental, 6/2
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
// End of the generated card header.
// Phase draft a65fb5253efe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::HungryMist
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{G}"))),
        ])
        .card();
