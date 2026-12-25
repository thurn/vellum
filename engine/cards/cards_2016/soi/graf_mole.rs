// Generated from the card store by `just card header`: notes go below the end marker.
//! Graf Mole {2}{G}
//! Creature — Mole Beast, 2/4
//!
//! Whenever you sacrifice a Clue, you gain 3 life.
// End of the generated card header.
// Provisional (unread ab97123d36c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrafMole
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
            )
        },
    )
    .effect(&gain_life(you(), 3))])
    .card();
