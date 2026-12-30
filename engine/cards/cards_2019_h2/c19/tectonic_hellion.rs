// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Hellion {5}{R}{R}
//! Creature — Hellion, 8/5
//!
//! Haste
//! Whenever this creature attacks, each player who controls the most lands sacrifices two lands of
//! their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The lands that "you" control, read for each player in turn.
const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));
const CONTROLS_THE_MOST_LANDS: Condition = Condition::Compare(
    LANDS,
    Comparison::AtLeast,
    Amount::Most(Players::EachPlayer, &LANDS),
);
const LEADERS: Players = Players::Who(&Players::EachPlayer, &CONTROLS_THE_MOST_LANDS);

pub static CARD: CardDef = Printed::TectonicHellion
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&sacrifice_chosen(
        LEADERS,
        Filter::Types(Types::LAND),
        2,
    ))])
    .card();
