// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Mode {1}{G}
//! Instant
//!
//! Teamwork 1 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 1 or more.)
//! Target creature gets +2/+2 and gains trample until end of turn. Also put a +1/+1 counter on that
//! creature if this spell was cast using teamwork.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastMode
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Teamwork),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .casting(&[CastingOption::Teamwork(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const USING_TEAMWORK: Action = Action::Cast {
        player: P0,
        card: Card::BeastMode,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Beast Mode with teamwork buffs and adds a +1/+1 counter")
            .interaction(&[Card::HillGiant])
            .hand(P0, &[Card::BeastMode])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::HillGiant,
                    Card::GrizzlyBears,
                ],
            )
            .actions(&[
                USING_TEAMWORK,
                ME.targets(Card::HillGiant),
                ME.picks(Card::GrizzlyBears),
                Resolve,
                ME.tapped(Card::GrizzlyBears, 1),
                ME.pt(Card::HillGiant, 6, 6),
                ME.counters(Card::HillGiant, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Beast Mode without teamwork buffs without a counter")
            .interaction(&[Card::HillGiant])
            .hand(P0, &[Card::BeastMode])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::HillGiant,
                    Card::GrizzlyBears,
                ],
            )
            .actions(&[
                ME.casts(Card::BeastMode),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.tapped(Card::GrizzlyBears, 0),
                ME.pt(Card::HillGiant, 5, 5),
                ME.counters(Card::HillGiant, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Beast Mode still adds a counter if the tapped creature is removed")
            .interaction(&[Card::Murder, Card::HillGiant])
            .hand(P0, &[Card::BeastMode])
            .hand(P1, &[Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::HillGiant,
                    Card::GrizzlyBears,
                ],
            )
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                USING_TEAMWORK,
                ME.targets(Card::HillGiant),
                ME.picks(Card::GrizzlyBears),
                THEM.casts(Card::Murder),
                THEM.targets(Card::GrizzlyBears),
                Resolve,
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.pt(Card::HillGiant, 6, 6),
                ME.counters(Card::HillGiant, CounterKind::PlusOne, 1),
            ]),
    ];
}
