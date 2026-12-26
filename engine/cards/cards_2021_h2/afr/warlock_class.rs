// Generated from the card store by `just card header`: notes go below the end marker.
//! Warlock Class {B}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! At the beginning of your end step, if a creature died this turn, each opponent loses 1 life.
//! {1}{B}: Level 2
//! When this Class becomes level 2, look at the top three cards of your library. Put one of them
//! into your hand and the rest into your graveyard.
//! {6}{B}: Level 3
//! At the beginning of your end step, each opponent loses life equal to the life they lost this
//! turn. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarlockClass
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&lose_life(each_opponent(), 1)),
        Ability::level(2, Cost::mana(mana("{1}{B}"))),
        Ability::becomes_class_level::<2>().effect(&dig_choose(
            you(),
            3,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
        Ability::level(3, Cost::mana(mana("{6}{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .at_class_level(3)
            .effect(&for_each_player(
                each_opponent(),
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn),
                },
            )),
    ])
    .card();
