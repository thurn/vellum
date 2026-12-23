// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent of the Pass {5}{U}{U}
//! Creature — Serpent, 6/5
//!
//! If there are three or more Lesson cards in your graveyard, you may cast this spell as though it
//! had flash.
//! This spell costs {1} less to cast for each noncreature, nonland card in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If there are three or more Lesson cards in your graveyard".
static THREE_LESSONS: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Subtype(Subtype::Lesson),
    )),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

/// "This spell costs {1} less to cast for each noncreature, nonland card in your graveyard."
static LESS_FOR_EACH_CARD: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[noncreature(), nonland()]),
)));

pub static CARD: CardDef = Printed::SerpentOfThePass
    .flash_if(&THREE_LESSONS)
    .abilities(&[Ability::rule_change(&LESS_FOR_EACH_CARD).on_the_stack()])
    .card();
