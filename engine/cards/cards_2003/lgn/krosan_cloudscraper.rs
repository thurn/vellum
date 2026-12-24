// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Cloudscraper {7}{G}{G}{G}
//! Creature — Beast Mutant, 13/13
//!
//! At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.
//! Morph {7}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread ea924eb1bd60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KrosanCloudscraper
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{G}{G}"))),
        ])
        .casting(&[CastingOption::Morph(Cost::mana(mana("{7}{G}{G}")))])
        .card();
