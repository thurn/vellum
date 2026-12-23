// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor {W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Honor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ]))])
    .card();
