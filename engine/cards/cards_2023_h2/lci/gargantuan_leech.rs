// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargantuan Leech {7}{B}
//! Creature — Leech, 5/5
//!
//! This spell costs {1} less to cast for each Cave you control and each Cave card in your
//! graveyard.
//! Lifelink
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&Objects::And(
    &permanents(Filter::All(&[Filter::Subtype(Subtype::Cave), yours()])),
    &cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Subtype(Subtype::Cave),
    ),
)));

pub static CARD: CardDef = Printed::GargantuanLeech
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&LESS).on_the_stack()])
    .card();
