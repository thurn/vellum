// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakandan Royal Guard {4}{G}
//! Creature — Human Soldier Hero, 4/4
//!
//! Vigilance
//! When this creature enters, put a +1/+1 counter on target creature. If that creature is another
//! Hero, put two +1/+1 counters on it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WakandanRoyalGuard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(
                Objects::Other(&Objects::Target(SpecIx::new(0))),
                Filter::Subtype(Subtype::Hero),
            ),
            &add_counters(target(), CounterKind::PlusOne, 2),
            &add_counters(target(), CounterKind::PlusOne, 1),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Wakandan Royal Guard puts only one counter on itself, a Hero that is not another",
    )
    .battlefield(P0, &[Card::Forest; 5])
    .hand(P0, &[Card::WakandanRoyalGuard])
    .actions(&[
        ME.casts(Card::WakandanRoyalGuard),
        Resolve,
        Resolve,
        ME.pt(Card::WakandanRoyalGuard, 5, 5),
    ])];
}
