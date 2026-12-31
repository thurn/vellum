// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderscale Wurm {4}{G}{G}{G}
//! Creature — Wurm, 7/7
//!
//! Trample
//! When this creature enters, if your life total is less than 7, your life total becomes 7.
//! As long as you have 7 or more life, damage that would reduce your life total to less than 7
//! reduces it to 7 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderscaleWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::LessThan,
                Amount::Fixed(7),
            ))
            .effect(&set_life(you(), Amount::Fixed(7))),
        Ability::replacing(&Replacement::damage_life_floor(7)).only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Elderscale Wurm keeps damage from taking its controller below 7 life")
                .interaction(&[Card::LavaAxe])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::LavaAxe])
                .library(P0, &[Card::Island; 20])
                .life(P1, 8)
                .battlefield(P1, &[Card::ElderscaleWurm])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LavaAxe),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 7,
                    }),
                ]),
        ];
}
