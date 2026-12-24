// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Cloudscraper {7}{G}{G}{G}
//! Creature — Beast Mutant, 13/13
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
//! Morph {7}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft ea924eb1bd60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KrosanCloudscraper
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{G}"))),
        ])
        .casting(&[CastingOption::Morph(Cost::mana(mana("{7}{G}{G}")))])
        .card();
