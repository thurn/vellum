// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of the Fields {1}{W}{W}
//! Instant
//!
//! You gain 4 life. Then if an opponent has more life than you, return Pulse of the Fields to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread 3dda8537702c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseOfTheFields
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 4),
        if_then(
            Condition::Compare(
                Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
                Comparison::MoreThan,
                Amount::Life(Players::You),
            ),
            &return_to_hand(this()),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .card();
