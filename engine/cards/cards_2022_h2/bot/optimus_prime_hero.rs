// Generated from the card store by `just card header`: notes go below the end marker.
//! Optimus Prime, Hero {3}{U}{R}{W}
//! Legendary Artifact Creature — Robot, 4/8
//!
//! More Than Meets the Eye {2}{U}{R}{W} (You may cast this card converted for {2}{U}{R}{W}.)
//! At the beginning of each end step, bolster 1. (Choose a creature with the least toughness among
//! creatures you control and put a +1/+1 counter on it.)
//! When Optimus Prime dies, return it to the battlefield converted under its owner's control.
//!
//! Optimus Prime, Autobot Leader
//! Legendary Artifact — Vehicle, 6/8
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Trample
//! Whenever you attack, bolster 2. The chosen creature gains trample until end of turn. When that
//! creature deals combat damage to a player this turn, convert Optimus Prime.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, KeywordEffect, Subject};

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{2}{U}{R}{W}"))];

pub static CARD: CardDef = card_with_shape(
    Card::OptimusPrimeHero,
    PrintedShape::OptimusPrimeHero,
    &[
        Printed::OptimusPrimeHero
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
                    .effect(&bolster(1)),
                Ability::triggered(&Trigger::DIES).effect(&Effect::Keyword(
                    &KeywordEffect::ReturnConverted(this_card_in_graveyard()),
                )),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])]),
        Printed::OptimusPrimeAutobotLeader
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
                    bolster(2),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::TRAMPLE)],
                        Duration::EndOfTurn,
                    ),
                    delay_with(2, those()),
                ])),
                // "That creature" is the one that was bolstered.
                Ability::triggered(
                    &const {
                        Trigger::deals_damage(
                            Subject::Carried(Filter::Types(Types::CREATURE)),
                            Dealing::Combat,
                            DealtTo::Player,
                        )
                        .until(Duration::EndOfTurn)
                    },
                )
                .effect(&Effect::Keyword(&KeywordEffect::Convert(this()))),
            ]),
    ],
);
