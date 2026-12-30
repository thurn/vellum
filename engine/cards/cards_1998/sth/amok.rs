// Generated from the card store by `just card header`: notes go below the end marker.
//! Amok {1}{R}
//! Enchantment
//!
//! {1}, Discard a card at random: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Amok
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard_at_random(1)]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the card discarded at random pays for a +1/+1 counter")
                .battlefield(P0, &[Card::Amok, Card::Mountain, Prop::Vanilla])
                .hand(P0, &[Card::Island])
                .actions(&[
                    ME.activates(Card::Amok, 0),
                    Resolve,
                    ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                    ME.has(Zone::Graveyard, Card::Island, 1),
                ]),
        ];
}
