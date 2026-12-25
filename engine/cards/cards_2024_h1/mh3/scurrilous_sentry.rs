// Generated from the card store by `just card header`: notes go below the end marker.
//! Scurrilous Sentry {3}{B}
//! Creature — Human Knight Rogue, 2/3
//!
//! Menace
//! Whenever this creature enters or attacks, it connives. (Draw a card, then discard a card. If you
//! discarded a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScurrilousSentry
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS)).effect(&connives(this())),
    ])
    .card();
