// Generated from the card store by `just card header`: notes go below the end marker.
//! Courage in Crisis {2}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature, then proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread a3717514c805, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourageInCrisis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Proliferate,
        ]))])
    .card();
