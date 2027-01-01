// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Plunder {U/B}{U/B}{U/B}{U/B}
//! Instant
//!
//! You may cast target instant or sorcery card from an opponent's graveyard without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryPlunder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                Filter::Owned(&Players::EachOpponent),
            ]),
        ))
        .effect(&may_cast_on(you(), target(), &CastTerms::FREE))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Memory Plunder casts a Divination from an opponent's graveyard")
                .interaction(&[Card::Divination])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .hand(P0, &[Card::MemoryPlunder])
                .library(P0, &[Card::Island; 20])
                .graveyard(P1, &[Card::Divination])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::MemoryPlunder),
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
                        card: Some(Card::MemoryPlunder),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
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
