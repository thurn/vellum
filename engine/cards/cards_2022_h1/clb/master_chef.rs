// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Chef {2}{G}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "This creature enters with an additional +1/+1 counter on it"
//! and "Other creatures you control enter with an additional +1/+1 counter on them."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterChef
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0), Modification::grant(1)],
    })])
    .grants(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[creature(), yours()]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
    ])
    .card();
