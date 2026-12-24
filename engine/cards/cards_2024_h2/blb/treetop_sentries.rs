// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Sentries {3}{G}
//! Creature — Squirrel Archer, 2/4
//!
//! Reach
//! When this creature enters, you may forage. If you do, draw a card. (To forage, exile three cards
//! from your graveyard or sacrifice a Food.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopSentries
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(you(), Cost::part(&CostPart::FORAGE)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
