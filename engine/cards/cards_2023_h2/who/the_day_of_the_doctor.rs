// Generated from the card store by `just card header`: notes go below the end marker.
//! The Day of the Doctor {3}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Exile cards from the top of your library until you exile a legendary card. You may
//! play that card for as long as this Saga remains on the battlefield. Put the rest of those exiled
//! cards on the bottom of your library in a random order.
//! IV — Choose up to three Doctors. You may exile all other creatures. If you do, this Saga deals
//! 13 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIG: Effect = sequence(&[
    Effect::ExileUntil {
        player: you(),
        matching: ExileMatch::Card {
            filter: Filter::Supertypes(Supertypes::LEGENDARY),
            below: None,
        },
        when_found: &permit_cast(
            you(),
            those(),
            Duration::WhileSource(SourceBound::REMAINS),
            CastTerms::PLAIN.played(),
        ),
    },
    // The exiling stops at the first legendary card, so the others are those that aren't.
    put_into_library(
        Objects::Matching(
            &Objects::Those,
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
        ),
        LibraryPosition::BottomRandom,
    ),
]);

pub static CARD: CardDef = Printed::TheDayOfTheDoctor
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&DIG),
        Ability::chapter(4).effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: permanents(Filter::Subtype(Subtype::Doctor)),
                count: Amount::Fixed(3),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            may(
                you(),
                &sequence(&[
                    exile(except_those(&permanents(creature()))),
                    Effect::DealDamage {
                        to: Recipients::Players(you()),
                        amount: Amount::Fixed(13),
                    },
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Day of the Doctor's exiled cards are lost with the Saga")
                .interaction(&[
                    Card::AcademyRuins,
                    Card::ArcadeGannon,
                    Card::ThaliaGuardianOfThraben,
                    Card::TheNinthDoctor,
                    Card::YawgmothsBargain,
                    Card::Plateau,
                ])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::YawgmothsBargain,
                        Card::TheNinthDoctor,
                        Card::Plateau,
                        Card::Plateau,
                        Card::Plateau,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::TheDayOfTheDoctor])
                .library(
                    P0,
                    &[
                        Card::ThaliaGuardianOfThraben,
                        "Memnite",
                        "Memnite",
                        "Memnite",
                        "Memnite",
                        Card::ArcadeGannon,
                        Card::AcademyRuins,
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
                    Action::cast(P0, Card::TheDayOfTheDoctor),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::AcademyRuins),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::AcademyRuins),
                        count: 0,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::AcademyRuins),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::AcademyRuins),
                        count: 0,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::AcademyRuins),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::AcademyRuins),
                        count: 0,
                    }),
                    Action::PlayLand {
                        player: P0,
                        card: Card::AcademyRuins,
                    },
                    Action::cast(P0, Card::ThaliaGuardianOfThraben),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::CastAvailable {
                        player: P0,
                        zone: Zone::Exile,
                        card: Card::ArcadeGannon,
                        available: true,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::ChooseUpTo, Card::TheNinthDoctor),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 7,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::CastAvailable {
                        player: P0,
                        zone: Zone::Exile,
                        card: Card::ArcadeGannon,
                        available: false,
                    }),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 7,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ThaliaGuardianOfThraben),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::TheNinthDoctor,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::AcademyRuins,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::ArcadeGannon),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 7,
                    }),
                ]),
        ];
}
