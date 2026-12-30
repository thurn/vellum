// Generated from the card store by `just card header`: notes go below the end marker.
//! Lae'zel, Vlaakith's Champion {2}{W}
//! Legendary Creature — Gith Warrior, 3/3
//!
//! If you would put one or more counters on a creature or planeswalker you control or on yourself,
//! put that many plus one of each of those kinds of counters on that permanent or player instead.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_MORE: Replacement = Replacement::counters_you_put(
    &Filter::All(&[
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        yours(),
    ]),
    Players::You,
    Rewrite::Plus(1),
);

pub static CARD: CardDef = Printed::LaezelVlaakithsChampion
    .abilities(&[
        Ability::replacing(&ONE_MORE),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
