// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Scavenger {3}{B}
//! Creature — Ogre Warrior, 3/3
//!
//! When this creature enters, you may sacrifice another creature. If you do, put two +1/+1 counters
//! on this creature, then scry 2.
// End of the generated card header.
// Provisional (unread bc4726ae6570, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityScavenger
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
        ),
        if_then(
            Condition::Did,
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 2),
                scry(you(), 2),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
