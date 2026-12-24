// Generated from the card store by `just card header`: notes go below the end marker.
//! Raiders' Wake {3}{B}
//! Enchantment
//!
//! Whenever an opponent discards a card, that player loses 2 life.
//! Raid — At the beginning of your end step, if you attacked this turn, target opponent discards a
//! card.
// End of the generated card header.
// Provisional (unread 3806d46affad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaidersWake
    .abilities(&[
        Ability::triggered(&Trigger::discards(each_opponent()))
            .effect(&lose_life(that_player(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
