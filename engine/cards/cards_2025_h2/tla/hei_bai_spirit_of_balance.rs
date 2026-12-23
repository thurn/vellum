// Generated from the card store by `just card header`: notes go below the end marker.
//! Hei Bai, Spirit of Balance {2}{W/B}{W/B}
//! Legendary Creature — Bear Spirit, 3/3
//!
//! Whenever Hei Bai enters or attacks, you may sacrifice another creature or artifact. If you do,
//! put two +1/+1 counters on Hei Bai.
//! When Hei Bai leaves the battlefield, put its counters on target creature you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_OR_ARTIFACT: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

static SACRIFICE_FOR_COUNTERS: Effect = sequence(&[
    may(you(), &sacrifice_another(you(), CREATURE_OR_ARTIFACT)),
    if_then(
        Condition::Did,
        &add_counters(this(), CounterKind::PlusOne, 2),
    ),
]);

pub static CARD: CardDef = Printed::HeiBaiSpiritOfBalance
    .abilities(&[
        when_enters(&SACRIFICE_FOR_COUNTERS),
        whenever_attacks(&SACRIFICE_FOR_COUNTERS).in_paragraph_before(),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();
