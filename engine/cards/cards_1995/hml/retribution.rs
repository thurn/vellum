// Generated from the card store by `just card header`: notes go below the end marker.
//! Retribution {2}{R}{R}
//! Sorcery
//!
//! Choose two target creatures controlled by the same opponent. That player chooses and sacrifices
//! one of those creatures. Put a -1/-1 counter on the other.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIRST: Objects = target();
const SECOND: Objects = nth_target(1);
const BOTH: Objects = Objects::And(&FIRST, &SECOND);

pub static CARD: CardDef = Printed::Retribution
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            TargetSpec::creature().controlled_by_target(0),
        ])
        // The choice is remembered before the sacrifice, so that a player who can't sacrifice
        // still gets the counter only on the creature that wasn't chosen (CR 609.3).
        .effect(&sequence(&[
            choose(
                Players::ControllerOf(BOTH),
                BOTH,
                Prompt::new(Purpose::Sacrifice).most(1),
            ),
            if_else(
                Condition::Is(those(), Filter::OneOf(&FIRST)),
                &sequence(&[
                    sacrifice(FIRST),
                    add_counters(SECOND, CounterKind::MinusOne, 1),
                ]),
                &sequence(&[
                    sacrifice(SECOND),
                    add_counters(FIRST, CounterKind::MinusOne, 1),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a player who can't sacrifice gets a counter on only the other creature")
                .interaction(&[Card::TajuruPreserver])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Retribution])
                .battlefield(
                    P1,
                    &[Card::GrizzlyBears, Card::HillGiant, Card::TajuruPreserver],
                )
                .actions(&[
                    ME.casts(Card::Retribution),
                    ME.targets(Card::GrizzlyBears),
                    ME.targets(Card::HillGiant),
                    Resolve,
                    THEM.picks(Card::GrizzlyBears),
                    THEM.controls(Card::GrizzlyBears, 1),
                    // The 3/3 took the counter, and the 2/2 that was chosen did not.
                    THEM.pt(Card::HillGiant, 2, 2),
                    THEM.pt(Card::GrizzlyBears, 2, 2),
                ]),
        ];
}
