// Generated from the card store by `just card header`: notes go below the end marker.
//! Enclave Elite {2}{U}
//! Creature — Merfolk Soldier, 2/2
//!
//! Multikicker {1}{U} (You may pay an additional {1}{U} any number of times as you cast this
//! spell.)
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! This creature enters with a +1/+1 counter on it for each time it was kicked.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnclaveElite
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::TimesKicked),
    ))])
    .casting(&[CastingOption::Multikicker(mana("{1}{U}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELITE: &str = Card::EnclaveElite;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Enclave Elite kicked twice enters with two +1/+1 counters")
            .hand(P0, &[ELITE])
            .battlefield(P0, &[Card::Island; 7])
            .actions(&[
                ME.casts(ELITE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                ME.pt(ELITE, 4, 4),
            ]),
        Scenario::new("Enclave Elite kicked once enters with one +1/+1 counter")
            .hand(P0, &[ELITE])
            .battlefield(P0, &[Card::Island; 5])
            .actions(&[
                ME.casts(ELITE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.pt(ELITE, 3, 3),
            ]),
        Scenario::new("Enclave Elite cast without kicking is a 2/2")
            .hand(P0, &[ELITE])
            .battlefield(P0, &[Card::Island; 5])
            .actions(&[
                ME.casts(ELITE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.pt(ELITE, 2, 2),
            ]),
    ];
}
