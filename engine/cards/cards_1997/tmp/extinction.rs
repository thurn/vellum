// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinction {4}{B}
//! Sorcery
//!
//! Destroy all creatures of the creature type of your choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Extinction
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        destroy(permanents(Filter::All(&[
            creature(),
            Filter::Chosen(ChosenKind::CreatureType),
        ]))),
    ]))])
    .card();
