// Generated from the card store by `just card header`: notes go below the end marker.
//! Executioner's Swing {W}{B}
//! Instant
//!
//! Target creature that dealt damage this turn gets -5/-5 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExecutionersSwing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::DealtDamageAsSourceThisTurn]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, -5)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWING: &str = Card::ExecutionersSwing;
    const GRIZZLY: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Executioner's Swing kills a creature that dealt combat damage this turn",
            )
            .at(1, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .battlefield(P1, &[GRIZZLY])
            .hand(P0, &[SWING])
            .actions(&[
                THEM.attacks_with(GRIZZLY),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.passes(),
                ME.casts(SWING),
                THEM.controls(GRIZZLY, 0),
            ]),
        ];
}
