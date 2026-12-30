// Generated from the card store by `just card header`: notes go below the end marker.
//! Wyll, Blade of Frontiers {1}{R}
//! Legendary Creature — Human Warlock, 1/1
//!
//! If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest
//! roll.
//! Whenever you roll one or more dice, put a +1/+1 counter on Wyll.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WyllBladeOfFrontiers
    .abilities(&[
        Ability::replacing(&Replacement::roll_die_advantage(Players::You)),
        Ability::triggered(&Trigger::rolled_dice(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
