// Generated from the card store by `just card header`: notes go below the end marker.
//! Navigator's Ruin {2}{U}
//! Enchantment
//!
//! Raid — At the beginning of your end step, if you attacked this turn, target opponent mills four
//! cards.
// End of the generated card header.
// Provisional (unread b81a5bf1aa20, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NavigatorsRuin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::opponent())
            .effect(&mill(target_player(), 4)),
    ])
    .card();
