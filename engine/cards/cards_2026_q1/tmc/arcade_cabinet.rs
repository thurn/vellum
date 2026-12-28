// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcade Cabinet {3}
//! Artifact
//!
//! When this artifact enters, put a +1/+1 counter on each of up to four target creatures.
//! {2}, {T}, Sacrifice a token: Double the number of each kind of counter on target creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef =
    Printed::ArcadeCabinet
        .abilities(&[
            when_enters(&add_counters(target(), CounterKind::PlusOne, 1)).target(
                &TargetSpec::up_to(4, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            ),
            Ability::activated(Cost::of(
                mana("{2}"),
                &[CostPart::TAP, CostPart::sacrifice(Filter::Token)],
            ))
            .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
            .effect(&double_each_kind_of_counter(target())),
        ])
        .card();
