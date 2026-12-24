// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Rig-Hauler {3}{U}
//! Creature — Human Pirate, 3/2
//!
//! Raid — When this creature enters, if you attacked this turn, you may return target creature to
//! its owner's hand.
// End of the generated card header.
// Provisional (unread 1bd20369edf0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeRigHauler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::creature())
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
