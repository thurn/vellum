// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for the Nihil Stone {B}
//! Enchantment
//!
//! Whenever an opponent discards a card, you may put a quest counter on this enchantment.
//! At the beginning of each opponent's upkeep, if that player has no cards in hand and this
//! enchantment has two or more quest counters on it, you may have that player lose 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuestForTheNihilStone
    .abilities(&[
        Ability::triggered(&Trigger::discards(each_opponent()))
            .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::All(&[
                Condition::Compare(
                    Amount::Count(&hand_of(&Players::ThatPlayer)),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Quest),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
            ]))
            .effect(&may(you(), &lose_life(that_player(), 5))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
