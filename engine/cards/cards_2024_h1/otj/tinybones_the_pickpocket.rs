// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinybones, the Pickpocket {B}
//! Legendary Creature — Skeleton Rogue, 1/1
//!
//! Deathtouch
//! Whenever Tinybones deals combat damage to a player, you may cast target nonland permanent card
//! from that player's graveyard, and mana of any type can be spent to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinybonesThePickpocket
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    nonland(),
                ]))
                .that_player_controls(),
            )
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::PLAIN.any_mana() },
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tinybones casts a creature card from an opponent's graveyard")
                .interaction(&[Card::RagingGoblin])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(P0, &[Card::TinybonesThePickpocket, Card::Swamp])
                .library(P0, &[Card::Island; 20])
                .graveyard(P1, &[Card::RagingGoblin])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, Card::TinybonesThePickpocket),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::RagingGoblin,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::RagingGoblin,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Swamp,
                        count: 1,
                    }),
                ]),
        ];
}
