// Generated from the card store by `just card header`: notes go below the end marker.
//! Dinrova Horror {4}{U}{B}
//! Creature — Horror, 4/4
//!
//! When this creature enters, return target permanent to its owner's hand, then that player
//! discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DinrovaHorror
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            return_to_hand(target()),
            discard(Players::OwnerOf(target()), 1),
        ]))])
    .card();
