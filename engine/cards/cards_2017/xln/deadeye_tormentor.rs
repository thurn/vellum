// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Tormentor {2}{B}
//! Creature — Human Pirate, 2/2
//!
//! Raid — When this creature enters, if you attacked this turn, target opponent discards a card.
// End of the generated card header.
// Provisional (unread 857e1f37c102, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeTormentor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
