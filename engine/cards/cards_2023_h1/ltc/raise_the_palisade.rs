// Generated from the card store by `just card header`: notes go below the end marker.
//! Raise the Palisade {4}{U}
//! Sorcery
//!
//! Choose a creature type. Return all creatures that aren't of the chosen type to their owners'
//! hands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaiseThePalisade
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        return_to_hand(permanents(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Chosen(ChosenKind::CreatureType)),
        ]))),
    ]))])
    .card();
