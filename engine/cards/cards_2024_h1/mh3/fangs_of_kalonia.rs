// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangs of Kalonia {1}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control, then double the number of +1/+1 counters on
//! each creature that had a +1/+1 counter put on it this way.
//! Overload {4}{G}{G} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangsOfKalonia
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                double_counters(Objects::GotCounters, CounterKind::PlusOne),
            ])),
        Ability::spell().effect(&sequence(&[
            add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
            double_counters(Objects::GotCounters, CounterKind::PlusOne),
        ])),
    ])
    .casting(&[CastingOption::overload(mana("{4}{G}{G}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANGS: &str = Card::FangsOfKalonia;
    const BEARS: &str = Card::GrizzlyBears;
    const VORINCLEX: &str = Card::VorinclexMonstrousRaider;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Fangs of Kalonia doubles nothing on a creature Vorinclex keeps from getting a counter",
    )
    .interaction(&[VORINCLEX])
    .hand(P0, &[FANGS])
    .battlefield(P0, &[FOREST, FOREST])
    .permanents(
        P0,
        &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)],
    )
    .battlefield(P1, &[VORINCLEX])
    .actions(&[
        ME.casts(FANGS),
        ME.creature(BEARS, true),
        Resolve,
        ME.counters(BEARS, CounterKind::PlusOne, 2),
    ])];
}
