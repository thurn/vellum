// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocco, Cabaretti Caterer {X}{R}{G}{W}
//! Legendary Creature — Elf Druid, 3/1
//!
//! When Rocco enters, if you cast it, you may search your library for a creature card with mana
//! value X or less, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread f9f0f57573e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoccoCabarettiCaterer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
                Found::OntoBattlefield,
            ),
        ))])
    .card();
