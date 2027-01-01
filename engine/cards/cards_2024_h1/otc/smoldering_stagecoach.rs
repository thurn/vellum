// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Stagecoach {3}{R}
//! Artifact — Vehicle, */5
//!
//! Smoldering Stagecoach's power is equal to the number of instant and sorcery cards in your
//! graveyard.
//! Whenever this Vehicle attacks, the next instant spell and the next sorcery spell you cast this
//! turn each have cascade.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingStagecoach
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )))],
        }),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCascade(Filter::Types(Types::INSTANT)),
            )),
            Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCascade(Filter::Types(Types::SORCERY)),
            )),
        ])),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A spell cascaded into by the Stagecoach cascades again")
                .interaction(&[Card::AbsorbVis, Card::AngelsMercy])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[
                        Card::SmolderingStagecoach,
                        Card::EliteVanguard,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[Card::AbsorbVis])
                .library(
                    P0,
                    &[
                        Card::AngelsMercy,
                        Card::GoblinPiker,
                        Card::RagingGoblin,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::SmolderingStagecoach, 2),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::SmolderingStagecoach),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::AbsorbVis),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::AngelsMercy,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::GoblinPiker,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::GoblinPiker,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::RagingGoblin,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 16,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 31,
                    }),
                ]),
        ];
}
