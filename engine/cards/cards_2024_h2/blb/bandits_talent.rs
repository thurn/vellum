// Generated from the card store by `just card header`: notes go below the end marker.
//! Bandit's Talent {1}{B}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, each opponent discards two cards unless they discard a nonland card.
//! {B}: Level 2
//! At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they
//! lose 2 life.
//! {3}{B}: Level 3
//! At the beginning of your draw step, draw an additional card for each opponent who has one or
//! fewer cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanditsTalent
    .abilities(&[
        when_enters(&for_each_player(
            each_opponent(),
            &unless(
                &discard(that_player(), 2),
                that_player(),
                Cost::of_parts(&[CostPart::discard(Filter::Not(&Filter::Types(Types::LAND)))]),
            ),
        )),
        Ability::level(2, Cost::mana(mana("{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .at_class_level(2)
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtMost,
                Amount::Fixed(1),
            ))
            .effect(&lose_life(that_player(), 2)),
        Ability::level(3, Cost::mana(mana("{3}{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You))
            .at_class_level(3)
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::PlayersWho(
                    Players::EachOpponent,
                    &Condition::Compare(
                        Amount::Count(&hand_of(&Players::You)),
                        Comparison::AtMost,
                        Amount::Fixed(1),
                    ),
                ),
            }),
    ])
    .card();
