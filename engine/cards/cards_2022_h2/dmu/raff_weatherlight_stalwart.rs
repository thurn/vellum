// Generated from the card store by `just card header`: notes go below the end marker.
//! Raff, Weatherlight Stalwart {W}{U}
//! Legendary Creature — Human Wizard, 1/3
//!
//! Whenever you cast an instant or sorcery spell, you may tap two untapped creatures you control.
//! If you do, draw a card.
//! {3}{W}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::RaffWeatherlightStalwart
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::Chosen(
                            CostAction::Tap,
                            Chosen {
                                zone: Zone::Battlefield,
                                filter: Filter::All(&[
                                    Filter::Types(Types::CREATURE),
                                    Filter::Whose(&Players::You),
                                ]),
                                other: false,
                                measure: Measure::Count(2),
                            },
                        )],
                    ),
                ),
                if_then(if_you_do(), &draw(you(), 1)),
            ],
        )),
        Ability::activated(Cost::mana(mana("{3}{W}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
