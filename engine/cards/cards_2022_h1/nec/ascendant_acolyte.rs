// Generated from the card store by `just card header`: notes go below the end marker.
//! Ascendant Acolyte {4}{G}
//! Creature — Human Monk, 1/1
//!
//! This creature enters with a +1/+1 counter on it for each +1/+1 counter among other creatures you
//! control.
//! At the beginning of your upkeep, double the number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_CREATURES: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::AscendantAcolyte
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Counters(OTHER_CREATURES, CounterKind::PlusOne),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&double_counters(this(), CounterKind::PlusOne)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ACOLYTE: &str = Card::AscendantAcolyte;

    pub const SCENARIOS: &[Scenario] = &[
        // Two counters on your creature count, and the opponent's three don't.
        Scenario::new("Ascendant Acolyte enters with a counter for each on your other creatures")
            .permanents(
                P0,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 2)],
            )
            .permanents(
                P1,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 3)],
            )
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[ACOLYTE])
            .actions(&[ME.casts(ACOLYTE), Resolve, ME.pt(ACOLYTE, 3, 3)]),
    ];
}
