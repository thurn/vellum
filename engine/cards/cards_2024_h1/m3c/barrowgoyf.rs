// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrowgoyf {2}{B}
//! Creature — Lhurgoyf, */1+*
//!
//! Deathtouch, lifelink
//! Barrowgoyf's power is equal to the number of card types among cards in all graveyards and its
//! toughness is equal to that number plus 1.
//! Whenever this creature deals combat damage to a player, you may mill that many cards. If you do,
//! you may put a creature card from among them into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::Barrowgoyf
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(
                you(),
                &Effect::Mill {
                    player: you(),
                    count: Amount::Carried,
                },
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    may_choose(
                        you(),
                        Objects::Matching(&those(), creature()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Barrowgoyf offers only a creature card its own combat damage trigger milled",
        )
        .interaction(&[
            Card::InvasionOfZendikar,
            Card::Brainstorm,
            Card::Bitterblossom,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Barrowgoyf])
        .library(
            P0,
            &[
                Card::InvasionOfZendikar,
                Card::Plains,
                Card::Brainstorm,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .graveyard(P1, &[Card::Bitterblossom, Card::GrizzlyBears])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::choose(P0, DecisionKind::Attacker, Card::Barrowgoyf),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: None,
                count: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: Card::Barrowgoyf,
                token: false,
                power: 6,
                toughness: 7,
            }),
        ]),
        Scenario::new("Barrowgoyf offers nothing when its damage trigger mills no creature card")
            .interaction(&[Card::BaneslayerAngel, Card::Bitterblossom])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Barrowgoyf])
            .library(
                P0,
                &[
                    Card::Plains,
                    Card::BaneslayerAngel,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .graveyard(P1, &[Card::Bitterblossom])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::Barrowgoyf),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::answer(P0, DecisionKind::YesNo, Pick::No),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::Barrowgoyf,
                    token: false,
                    power: 4,
                    toughness: 5,
                }),
            ]),
    ];
}
