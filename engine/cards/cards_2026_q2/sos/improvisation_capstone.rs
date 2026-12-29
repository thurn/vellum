// Generated from the card store by `just card header`: notes go below the end marker.
//! Improvisation Capstone {5}{R}{R}
//! Sorcery — Lesson
//!
//! Exile cards from the top of your library until you exile cards with total mana value 4 or
//! greater. You may cast any number of spells from among them without paying their mana costs.
//! Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a
//! copy of it from exile without paying its mana cost at the beginning of each of your first main
//! phases.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImprovisationCapstone
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ExileThroughValue {
                players: you(),
                threshold: 4,
            }),
            may_cast_any_number_of_free(you(), those()),
        ])),
        Ability::paradigm(),
    ])
    .card();
