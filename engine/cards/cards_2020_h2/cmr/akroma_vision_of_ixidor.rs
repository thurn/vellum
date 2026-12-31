// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma, Vision of Ixidor {5}{W}{W}
//! Legendary Creature — Angel, 6/6
//!
//! Flying, first strike, vigilance, trample
//! At the beginning of each combat, until end of turn, each other creature you control gets +1/+1
//! if it has flying, +1/+1 if it has first strike, and so on for double strike, deathtouch, haste,
//! hexproof, indestructible, lifelink, menace, protection, reach, trample, vigilance, and partner.
//! Partner
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// +1/+1 for each other creature you control that has one of the listed abilities.
macro_rules! bonus {
    ($has:expr) => {
        modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                $has,
            ]))),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )
    };
}

pub static CARD: CardDef = Printed::AkromaVisionOfIxidor
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            bonus!(Filter::Keywords(Keywords::FLYING)),
            bonus!(Filter::Keywords(Keywords::FIRST_STRIKE)),
            bonus!(Filter::Keywords(Keywords::DOUBLE_STRIKE)),
            bonus!(Filter::Keywords(Keywords::DEATHTOUCH)),
            bonus!(Filter::Keywords(Keywords::HASTE)),
            bonus!(Filter::Keywords(Keywords::HEXPROOF)),
            bonus!(Filter::Keywords(Keywords::INDESTRUCTIBLE)),
            bonus!(Filter::Keywords(Keywords::LIFELINK)),
            bonus!(Filter::Keywords(Keywords::MENACE)),
            bonus!(Filter::HasProtection),
            bonus!(Filter::Keywords(Keywords::REACH)),
            bonus!(Filter::Keywords(Keywords::TRAMPLE)),
            bonus!(Filter::Keywords(Keywords::VIGILANCE)),
            bonus!(Filter::HasPartner),
        ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Akroma gives Shalai a bonus for flying and gives nothing to itself")
                .interaction(&[Card::ShalaiVoiceOfPlenty])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::AkromaVisionOfIxidor, Card::ShalaiVoiceOfPlenty])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::BalduvianBears])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::AkromaVisionOfIxidor,
                        token: false,
                        power: 6,
                        toughness: 6,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::ShalaiVoiceOfPlenty,
                        token: false,
                        power: 3,
                        toughness: 4,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::AkromaVisionOfIxidor,
                        token: false,
                        power: 6,
                        toughness: 6,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::BalduvianBears,
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: Card::BalduvianBears,
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::ShalaiVoiceOfPlenty,
                        token: false,
                        power: 4,
                        toughness: 5,
                    }),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::ShalaiVoiceOfPlenty,
                        token: false,
                        power: 3,
                        toughness: 4,
                    }),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::End,
                    },
                ]),
        ];
}
