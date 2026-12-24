// Generated from the card store by `just card header`: notes go below the end marker.
//! Rafter Demon {2}{B}{R}
//! Creature — Demon, 4/2
//!
//! Spectacle {3}{B}{R} (You may cast this spell for its spectacle cost rather than its mana cost if
//! an opponent lost life this turn.)
//! When this creature enters, if its spectacle cost was paid, each opponent discards a card.
// End of the generated card header.
// Provisional (unread cd8123ca3973, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RafterDemon
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Spectacle))
        .effect(&discard(each_opponent(), 1))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Spectacle,
        mana("{3}{B}{R}"),
    )])
    .card();
