// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord Atarka {5}{R}{G}
//! Legendary Creature — Elder Dragon, 8/8
//!
//! Flying, trample
//! When Dragonlord Atarka enters, it deals 5 damage divided as you choose among any number of
//! target creatures and/or planeswalkers your opponents control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonlordAtarka
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::permanent(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]))
            .range(0, 5),
        )
        .effect(&deal_divided(5))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dragonlord Atarka divides five between two targets as chosen")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::DragonlordAtarka])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Card::DragonlordAtarka),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::GreenCreature),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Dragonlord Atarka may choose no targets")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::DragonlordAtarka])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::DragonlordAtarka),
                Resolve,
                ME.target_count(0),
                stack(0),
                THEM.controls(Prop::GreenCreature, 1),
                THEM.life(20),
            ]),
        Scenario::new(
            "A target that changes controller takes none of its share of Atarka's damage",
        )
        .interaction(&[Card::Dominate])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[Card::DragonlordAtarka, Card::Dominate])
        .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
        .actions(&[
            ME.casts(Card::DragonlordAtarka),
            Resolve,
            ME.target_count(2),
            ME.targets(Prop::GreenCreature),
            ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
            ME.casts(Card::Dominate),
            ME.targets(Prop::GreenCreature),
            Resolve,
            Resolve,
            ME.controls(Prop::GreenCreature, 1),
            THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
        ]),
    ];
}
