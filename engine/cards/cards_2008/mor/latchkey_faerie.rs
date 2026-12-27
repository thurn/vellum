// Generated from the card store by `just card header`: notes go below the end marker.
//! Latchkey Faerie {3}{U}
//! Creature — Faerie Rogue, 3/1
//!
//! Flying
//! Prowl {2}{U} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Faerie or Rogue.)
//! When this creature enters, if its prowl cost was paid, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

pub static CARD: CardDef = Printed::LatchkeyFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1)).only_if(&Condition::Paid(CastingKind::Prowl))])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{2}{U}"))])
    .card();
