// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanabi Blast {1}{R}{R}
//! Instant
//!
//! Hanabi Blast deals 2 damage to any target. Return Hanabi Blast to its owner's hand, then discard
//! a card at random.
// End of the generated card header.
// Provisional (unread 8053a091486e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HanabiBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            return_to_hand(this()),
            discard_at_random(you(), Amount::Fixed(1)),
        ]))])
    .card();
