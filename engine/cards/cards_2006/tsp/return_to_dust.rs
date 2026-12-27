// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to Dust {2}{W}{W}
//! Instant
//!
//! Exile target artifact or enchantment. If you cast this spell during your main phase, you may
//! exile up to one other target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_ENCHANTMENT: Filter = Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT));

const CAST_IN_YOUR_MAIN_PHASE: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::ReturnToDust
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(ARTIFACT_OR_ENCHANTMENT),
            TargetSpec::up_to_one(TargetKind::Permanent, ARTIFACT_OR_ENCHANTMENT).distinct(),
        ])
        .effect(&sequence(&[
            exile(nth_target(0)),
            if_then(CAST_IN_YOUR_MAIN_PHASE, &may(you(), &exile(nth_target(1)))),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DUST: &str = Card::ReturnToDust;
    const FIRST: &str = Prop::Artifact;
    const SECOND: &str = Prop::Equipment;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Return to Dust cast in its caster's main phase exiles two")
            .battlefield(P0, &[Card::Plains; 4])
            .battlefield(P1, &[FIRST, SECOND])
            .hand(P0, &[DUST])
            .actions(&[
                ME.casts(DUST),
                ME.targets(FIRST),
                ME.target_count(1),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, FIRST, 1),
                THEM.has(Zone::Exile, SECOND, 1),
            ]),
        Scenario::new("Return to Dust cast on another player's turn exiles only the first")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains; 4])
            .battlefield(P1, &[FIRST, SECOND])
            .hand(P0, &[DUST])
            .actions(&[
                ME.casts(DUST),
                ME.targets(FIRST),
                ME.target_count(1),
                THEM.has(Zone::Exile, FIRST, 1),
                THEM.controls(SECOND, 1),
            ]),
    ];
}
