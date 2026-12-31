// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobilized District
//! Land
//!
//! {T}: Add {C}.
//! {4}: This land becomes a 3/3 Citizen creature with vigilance until end of turn. It's still a
//! land. This ability costs {1} less to activate for each legendary creature and planeswalker you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MobilizedDistrict
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{4}")))
            .costs_less_by(&Amount::Count(&permanents(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ]))))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Citizen),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mobilized District costs less for each legendary creature")
                .interaction(&[Card::RhysTheRedeemed, Card::WrathOfGod])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::MobilizedDistrict,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        "Isamaru, Hound of Konda",
                        Card::RhysTheRedeemed,
                    ],
                )
                .hand(P0, &[Card::WrathOfGod])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::MobilizedDistrict, 1),
                    Action::activate(P0, Card::MobilizedDistrict, 1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::WrathOfGod),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::MobilizedDistrict, 1),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::MobilizedDistrict,
                        token: false,
                        power: 3,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::MobilizedDistrict,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::MobilizedDistrict,
                        count: 0,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Plains,
                        count: 3,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Plains,
                        count: 0,
                    }),
                ]),
        ];
}
