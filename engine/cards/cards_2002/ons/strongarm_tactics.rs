// Generated from the card store by `just card header`: notes go below the end marker.
//! Strongarm Tactics {1}{B}
//! Sorcery
//!
//! Each player discards a card. Then each player who didn't discard a creature card this way loses
//! 4 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each player who owns none of the creature cards that were discarded.
const SPARED_NOTHING: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Not(&Condition::Compare(
        Amount::Count(&matching(
            &Objects::Those,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )),
);

pub static CARD: CardDef = Printed::StrongarmTactics
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard(each_player(), 1),
        lose_life(SPARED_NOTHING, 4),
    ]))])
    .card();
