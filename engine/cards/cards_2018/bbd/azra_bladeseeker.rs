// Generated from the card store by `just card header`: notes go below the end marker.
//! Azra Bladeseeker {2}{R}
//! Creature — Azra Warrior, 3/2
//!
//! When this creature enters, each player on your team may discard a card, then each player who
//! discarded a card this way draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DISCARDED: Condition = Condition::Compare(
    Amount::DiscardedThisWayBy(Players::You),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::AzraBladeseeker
    .abilities(&[when_enters(&sequence(&[
        for_each_player(
            Players::YOUR_TEAM,
            &may(that_player(), &discard(that_player(), 1)),
        ),
        draw(Players::Who(&Players::YOUR_TEAM, &DISCARDED), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
