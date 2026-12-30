// Generated from the card store by `just card header`: notes go below the end marker.
//! Grenzo, Dungeon Warden {X}{B}{R}
//! Legendary Creature — Goblin Rogue, 2/2
//!
//! Grenzo enters with X +1/+1 counters on it.
//! {2}: Put the bottom card of your library into your graveyard. If it's a creature card with power
//! less than or equal to Grenzo's power, put it onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature card with power at most Grenzo's.
const SMALL_CREATURE: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::Power,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Power(Objects::This)),
    ),
]);

pub static CARD: CardDef = Printed::GrenzoDungeonWarden
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&sequence(&[
            put_into_graveyard(bottom_of_library(&Players::You, &Amount::Fixed(1))),
            if_then(
                Condition::Is(those(), SMALL_CREATURE),
                &return_to_battlefield(those()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
