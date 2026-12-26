// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Demise {1}{B}{B}
//! Sorcery
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! All creatures get -2/-2 until end of turn. If you have the city's blessing, instead only
//! creatures your opponents control get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenDemise
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Holds(you(), PlayerDesignation::CitysBlessing),
        &modify(
            permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
        &modify(
            permanents(creature()),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("without city's blessing, all creatures get -2/-2")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::Vanilla])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::GoldenDemise])
            .actions(&[
                ME.casts(Card::GoldenDemise),
                Resolve,
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("with city's blessing, only opponents' creatures get -2/-2")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::GoldenDemise])
            .actions(&[
                ME.casts(Card::GoldenDemise),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
