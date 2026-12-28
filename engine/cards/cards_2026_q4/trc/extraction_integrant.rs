// Generated from the card store by `just card header`: notes go below the end marker.
//! Extraction Integrant {1}{B}
//! Artifact Creature — Borg, 1/1
//!
//! Artifact creatures you control have menace and "Whenever a creature blocks this creature, that
//! creature gets -1/-1 until end of turn."
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtractionIntegrant
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            yours(),
        ])),
        condition: None,
        modifications: &[
            Modification::AddKeywords(Keywords::MENACE),
            Modification::Grant(GrantIx::new(0)),
        ],
    })])
    .grants(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Extraction Integrant shrinks each of its blockers")
                .battlefield(P0, &[Card::ExtractionIntegrant])
                .battlefield(P1, &[Prop::Vanilla, Prop::GreenWhiteCreature])
                .actions(&[
                    ME.attacks_with(Card::ExtractionIntegrant),
                    THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    ME.chooses(DecisionKind::TriggerOrder, Card::ExtractionIntegrant),
                    Resolve,
                    Resolve,
                    THEM.pt(Prop::GreenWhiteCreature, 2, 2),
                ]),
        ];
}
