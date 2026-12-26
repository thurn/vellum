// Generated from the card store by `just card header`: notes go below the end marker.
//! Runaway Steam-Kin {1}{R}
//! Creature — Elemental, 1/1
//!
//! Whenever you cast a red spell, if this creature has fewer than three +1/+1 counters on it, put a
//! +1/+1 counter on this creature.
//! Remove three +1/+1 counters from this creature: Add {R}{R}{R}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FEWER_THAN_THREE: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::PlusOne),
    Comparison::LessThan,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::RunawaySteamKin
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .only_if(&FEWER_THAN_THREE)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove_n(CounterKind::PlusOne, 3)]),
            ManaSet::of(ManaColor::Red, 3),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIN: &str = Card::RunawaySteamKin;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A second Steam-Kin is a red spell that puts a counter on the first")
                .hand(P0, &[KIN])
                .battlefield(P0, &[KIN, Card::Mountain, Card::Mountain])
                .actions(&[
                    ME.casts(KIN),
                    Resolve,
                    ME.counters(KIN, CounterKind::PlusOne, 1),
                    Resolve,
                ]),
        ];
}
