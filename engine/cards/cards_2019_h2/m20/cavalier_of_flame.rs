// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalier of Flame {2}{R}{R}{R}
//! Creature — Elemental Knight, 6/5
//!
//! {1}{R}: Creatures you control get +1/+0 and gain haste until end of turn.
//! When this creature enters, discard any number of cards, then draw that many cards.
//! When this creature dies, it deals X damage to each opponent and each planeswalker they control,
//! where X is the number of land cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalierOfFlame
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        when_enters(&sequence(&[
            Effect::DiscardUpTo {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    each_opponent(),
                    permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                ),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::LAND),
                )),
            }),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Then]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
