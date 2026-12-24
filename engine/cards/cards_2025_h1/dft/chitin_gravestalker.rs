// Generated from the card store by `just card header`: notes go below the end marker.
//! Chitin Gravestalker {5}{B}
//! Creature — Insect Warrior, 5/4
//!
//! This spell costs {1} less to cast for each artifact and/or creature card in your graveyard.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
)));

pub static CARD: CardDef = Printed::ChitinGravestalker
    .abilities(&[
        Ability::rule_change(&LESS).on_the_stack(),
        Ability::cycling(mana("{2}")),
    ])
    .card();
