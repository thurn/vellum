// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Police Captain {1}{W}
//! Creature — Human Detective, 1/1
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature leaves the battlefield, put its +1/+1 counters on target creature you
//! control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelflessPoliceCaptain
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        when_leaves(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        })
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()]))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAPTAIN: &str = Card::SelflessPoliceCaptain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "returning the Captain to hand moves her counter although she did not die",
    )
    .interaction(&[Card::Unsummon])
    .battlefield(
        P0,
        &[Card::Plains, Card::Plains, Card::Island, Prop::Vanilla],
    )
    .hand(P0, &[CAPTAIN, Card::Unsummon])
    .actions(&[
        ME.casts(CAPTAIN),
        Resolve,
        ME.pt(CAPTAIN, 2, 2),
        ME.casts(Card::Unsummon),
        ME.targets(CAPTAIN),
        Resolve,
        ME.has(Zone::Hand, CAPTAIN, 1),
        Resolve,
        ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
    ])];
}
