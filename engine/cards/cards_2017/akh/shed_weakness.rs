// Generated from the card store by `just card header`: notes go below the end marker.
//! Shed Weakness {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. You may remove a -1/-1 counter from it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShedWeakness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            may(you(), &remove_counters(target(), CounterKind::MinusOne, 1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHED: &str = Card::ShedWeakness;
    const WEAKENED: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("it removes one of two -1/-1 counters")
            .battlefield(P0, &[Card::Forest])
            .permanents(
                P0,
                &[Permanent::new(WEAKENED).counters(CounterKind::MinusOne, 2)],
            )
            .hand(P0, &[SHED])
            .actions(&[
                ME.casts(SHED),
                Resolve,
                ME.yes(),
                ME.counters(WEAKENED, CounterKind::MinusOne, 1),
            ]),
        Scenario::new("a creature with no -1/-1 counter brings no question")
            .battlefield(P0, &[Card::Forest])
            .battlefield(P1, &[WEAKENED])
            .hand(P0, &[SHED])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(SHED),
                Resolve,
                THEM.pt(WEAKENED, 5, 5),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(WEAKENED, 3, 3),
            ]),
    ];
}
