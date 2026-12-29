// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari, the Inspiration {5}{U}{R}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying
//! Ward—Pay 5 life.
//! Instant and sorcery spells you cast have storm. (Whenever you cast an instant or sorcery spell,
//! copy it for each spell cast before it this turn. You may choose new targets for the copies.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismariTheInspiration
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(5)])),
        Ability::spells_have_storm(&const { Trigger::casts(Players::You, instant_or_sorcery()) }),
    ])
    .card();
