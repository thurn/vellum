// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Fencing {X}{B}
//! Instant
//!
//! Target creature gets -X/-X until end of turn. That creature gets an additional -3/-3 until end
//! of turn if you controlled a Faerie as you cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A Faerie that you control.
const A_FAERIE: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Faerie),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::FaerieFencing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::AsCast(&exists(&permanents(A_FAERIE))),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-3, -3)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Faerie Fencing stays stronger when its Faerie dies in response")
                .interaction(&[Card::LightningBolt, Card::FaerieMiscreant])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::FaerieMiscreant])
                .hand(P0, &[Card::FaerieFencing])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Mountain, "Silvercoat Lion"])
                .hand(P1, &[Card::LightningBolt])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::cast(P0, Card::FaerieFencing),
                    Action::answer(P0, DecisionKind::X, Pick::Number { n: 1 }),
                    Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                    Action::cast(P1, Card::LightningBolt),
                    Action::choose(P1, DecisionKind::Target, Card::FaerieMiscreant),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Silvercoat Lion"),
                        count: 1,
                    }),
                ]),
        ];
}
