// Generated from the card store by `just card header`: notes go below the end marker.
//! The Flesh Is Weak {2}{W}{U}{B}
//! Enchantment
//!
//! When this enchantment enters, put a +1/+1 counter on each creature you control.
//! Creatures you control with +1/+1 counters on them are artifacts in addition to their other
//! types.
//! Nonartifact creatures get -1/-1.
// End of the generated card header.
// Provisional (unread ffce73129a15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFleshIsWeak
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddTypes(Types::ARTIFACT)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .card();
