// Generated from the card store by `just card header`: notes go below the end marker.
//! Toph, the Blind Bandit {2}{G}
//! Legendary Creature — Human Warrior Ally, */3
//!
//! When Toph enters, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's
//! still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the
//! battlefield tapped.)
//! Toph's power is equal to the number of +1/+1 counters on lands you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TophTheBlindBandit
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(2))).target(&earthbend_target()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Counters(
                permanents(Filter::All(&[land(), yours()])),
                CounterKind::PlusOne,
            ))],
        }),
    ])
    .card();
