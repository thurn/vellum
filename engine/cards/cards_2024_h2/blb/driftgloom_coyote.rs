// Generated from the card store by `just card header`: notes go below the end marker.
//! Driftgloom Coyote {3}{W}{W}
//! Creature — Elemental Coyote, 3/4
//!
//! When this creature enters, exile target creature an opponent controls until this creature leaves
//! the battlefield. If that creature had power 2 or less, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPP_CREATURE: Filter = Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]);

pub static CARD: CardDef = Printed::DriftgloomCoyote
    .abilities(&[when_enters(&sequence(&[
        exile_until_this_leaves(target()),
        if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Fixed(2),
            ),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))
    .target(&TargetSpec::permanent(OPP_CREATURE))])
    .card();
