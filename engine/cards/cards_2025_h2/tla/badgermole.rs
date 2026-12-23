// Generated from the card store by `just card header`: notes go below the end marker.
//! Badgermole {4}{G}
//! Creature — Badger Mole, 4/4
//!
//! When this creature enters, earthbend 2. (Target land you control becomes a 0/0 creature with
//! haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to
//! the battlefield tapped.)
//! Creatures you control with +1/+1 counters on them have trample.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Badgermole
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(2))).target(&earthbend_target()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                yours(),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
