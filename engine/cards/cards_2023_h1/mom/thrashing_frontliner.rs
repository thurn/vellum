// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrashing Frontliner {1}{R}
//! Creature — Phyrexian Lizard, 2/2
//!
//! Trample
//! Whenever this creature attacks a battle, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrashingFrontliner
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_A_BATTLE).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Thrashing Frontliner gets +1/+1 when it attacks a battle")
                .interaction(&[Card::InvasionOfZendikar])
                .battlefield(P0, &[Card::ThrashingFrontliner, Card::InvasionOfZendikar])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::ThrashingFrontliner),
                    ME.chooses(DecisionKind::AttackTarget, Card::InvasionOfZendikar),
                    Resolve,
                    ME.pt(Card::ThrashingFrontliner, 3, 3),
                ]),
        ];
}
