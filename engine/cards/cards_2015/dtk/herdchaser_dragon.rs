// Generated from the card store by `just card header`: notes go below the end marker.
//! Herdchaser Dragon {5}{G}
//! Creature — Dragon, 3/3
//!
//! Flying, trample
//! Megamorph {5}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, put a +1/+1 counter on each other Dragon creature you
//! control.
// End of the generated card header.
// Provisional (unread 96a55354ab42, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerdchaserDragon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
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
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{5}{G}{G}")))])
    .card();
