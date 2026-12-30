// Generated from the card store by `just card header`: notes go below the end marker.
//! Cannibalize {1}{B}
//! Sorcery
//!
//! Choose two target creatures controlled by the same player. Exile one of those creatures and put
//! two +1/+1 counters on the other.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&target(), &nth_target(1));

/// Both targets still legal, so one of them has to be chosen.
const BOTH_LEGAL: Condition = Condition::All(&[
    Condition::Is(target(), Filter::Any),
    Condition::Is(nth_target(1), Filter::Any),
]);

/// The one chosen is exiled first, so the counters find only the other on the battlefield.
pub static CARD: CardDef = Printed::Cannibalize
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature().controlled_by_target(0),
        ])
        .effect(&sequence(&[
            // With one target illegal, the caster may choose the illegal one to exile, which
            // does nothing to it, so the counters go on the other.
            if_else(
                BOTH_LEGAL,
                &choose(you(), BOTH, Prompt::new(Purpose::Choose).most(1)),
                &may_choose(you(), BOTH, Prompt::new(Purpose::Choose).most(1)),
            ),
            exile(those()),
            add_counters(BOTH, CounterKind::PlusOne, 2),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("with one target gone, the caster may give the other the counters")
                .interaction(&[Card::Unsummon])
                .hand(P0, &[Card::Cannibalize])
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .hand(P1, &[Card::Unsummon])
                .battlefield(P1, &[Card::Island, Card::GrizzlyBears, Card::AirElemental])
                .actions(&[
                    ME.casts(Card::Cannibalize),
                    ME.targets(Card::GrizzlyBears),
                    THEM.casts(Card::Unsummon),
                    THEM.targets(Card::GrizzlyBears),
                    Resolve,
                    Resolve,
                    ME.no(),
                    THEM.counters(Card::AirElemental, CounterKind::PlusOne, 2),
                ]),
        ];
}
