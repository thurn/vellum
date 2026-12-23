// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebellious Captives {1}{G}
//! Creature — Human Peasant Ally, 2/2
//!
//! Exhaust — {6}: Put two +1/+1 counters on this creature, then earthbend 2. (Target land you
//! control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it.
//! When it dies or is exiled, return it to the battlefield tapped. Activate each exhaust ability
//! only once.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RebelliousCaptives
    .abilities(&[Ability::activated(Cost::of(ManaCost::generic(6), &[]))
        .exhaust()
        .target(&earthbend_target())
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            earthbend(target(), Amount::Fixed(2)),
        ]))])
    .card();
