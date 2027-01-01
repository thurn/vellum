// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Mindseeker {4}{U}{U}
//! Creature — Fish Illusion, 4/4
//!
//! Flying
//! When this creature enters, target opponent mills five cards. You may cast an instant or sorcery
//! spell from among them without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANT_OR_SORCERY: Filter =
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]);

pub static CARD: CardDef = Printed::JacesMindseeker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            mill(target_player(), 5),
            may_cast_on(you(), those(), &CastTerms::FREE.spells(&INSTANT_OR_SORCERY)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Jace's Mindseeker casts an instant milled from an opponent for free")
                .interaction(&[Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::JacesMindseeker])
                .library(P0, &[Card::Island; 20])
                .library(
                    P1,
                    &[
                        Card::SilvercoatLion,
                        Card::SilvercoatLion,
                        Card::LightningBolt,
                        Card::SilvercoatLion,
                        Card::SilvercoatLion,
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
                .actions(&[
                    Action::cast(P0, Card::JacesMindseeker),
                    Action::answer(
                        P0,
                        DecisionKind::CastOffer,
                        Pick::Cast {
                            card: Card::LightningBolt,
                            face: FaceIx::FRONT,
                            costs: Castings::NONE,
                        },
                    ),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::JacesMindseeker,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::SilvercoatLion),
                        count: 4,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                ]),
        ];
}
