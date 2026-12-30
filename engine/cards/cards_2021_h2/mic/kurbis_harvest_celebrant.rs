// Generated from the card store by `just card header`: notes go below the end marker.
//! Kurbis, Harvest Celebrant {X}{G}{G}
//! Legendary Creature — Treefolk, 0/0
//!
//! Kurbis enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast
//! it.
//! Remove a +1/+1 counter from Kurbis: Prevent all damage that would be dealt this turn to another
//! target creature with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KurbisHarvestCelebrant
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[creature(), with_counter(CounterKind::PlusOne)]),
                )
                .other(),
            )
            .effect(&prevent_all_damage(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KURBIS: &str = Card::KurbisHarvestCelebrant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the commander tax counts as mana spent to cast it")
                .format(GameFormat::Commander)
                .command_zone(P0, &[KURBIS])
                .command_zone(P1, &[Prop::Flier])
                .commander_casts(P0, 1)
                .battlefield(P0, &[Card::Forest; 5])
                .actions(&[
                    ME.casts(KURBIS),
                    ME.x(1),
                    Resolve,
                    ME.counters(KURBIS, CounterKind::PlusOne, 5),
                ]),
        ];
}
