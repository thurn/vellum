// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Indulgence {U}{B}
//! Instant
//!
//! Draw two cards. Then discard a card unless there are five or more mana values among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIVE_MANA_VALUES: Condition = Condition::Compare(
    Amount::Distinct(
        Quality::ManaValue,
        &cards_in(Zone::Graveyard, &Players::You, Filter::Any),
    ),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::TaintedIndulgence
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        if_then(Condition::Not(&FIVE_MANA_VALUES), &discard(you(), 1)),
    ]))])
    .card();
