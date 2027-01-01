// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanoth {3}{R}{R}
//! Creature — Beast, 3/3
//!
//! At the beginning of your upkeep, you may look at the top card of your library. You may cast it
//! without paying its mana cost if it's an instant or sorcery spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_IT: Effect = sequence(&[
    look_at(you(), top_of_library(&you(), 1)),
    if_then(
        Condition::Is(those(), instant_or_sorcery()),
        &may_cast_free(you(), those()),
    ),
]);

pub static CARD: CardDef = Printed::Galvanoth
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &CAST_IT)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Galvanoth casts a Divination from the top of the library for free")
                .interaction(&[Card::Divination])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(P0, &[Card::Galvanoth])
                .library(
                    P0,
                    &[
                        Card::Divination,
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
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::Divination,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Divination),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
