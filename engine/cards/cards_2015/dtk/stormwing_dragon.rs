// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormwing Dragon {5}{R}
//! Creature — Dragon, 3/3
//!
//! Flying, first strike
//! Megamorph {5}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you
//! control.
// End of the generated card header.
// Provisional (unread 71a8f10e5828, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormwingDragon
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{5}{R}{R}")))])
    .card();
