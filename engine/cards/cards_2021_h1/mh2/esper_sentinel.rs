// Generated from the card store by `just card header`: notes go below the end marker.
//! Esper Sentinel {W}
//! Artifact Creature — Human Soldier, 1/1
//!
//! Whenever an opponent casts their first noncreature spell each turn, draw a card unless that
//! player pays {X}, where X is this creature's power.
// End of the generated card header.
// Provisional (unread 3ca95cdcf458, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsperSentinel
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachOpponent, noncreature())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .where_x()
    .effect(&unless(
        &draw(you(), 1),
        that_player(),
        Cost::part(&CostPart::GenericFor(&Amount::Power(Objects::This))),
    ))])
    .card();
