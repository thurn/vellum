// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironclad Revolutionary {4}{B}{B}
//! Creature — Aetherborn Artificer, 4/4
//!
//! When this creature enters, you may sacrifice an artifact. If you do, put two +1/+1 counters on
//! this creature and each opponent loses 2 life.
// End of the generated card header.
// Provisional (unread e452c8752169, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IroncladRevolutionary
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
        ),
        if_then(
            Condition::Did,
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 2),
                lose_life(each_opponent(), 2),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
