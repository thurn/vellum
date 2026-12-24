// Generated from the card store by `just card header`: notes go below the end marker.
//! Ninja of the Hand {2}{B}
//! Creature — Human Ninja Villain, 2/2
//!
//! Deathtouch
//! Power-up — {4}{B}: Each opponent discards a card. Put a +1/+1 counter on this creature.
//! (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this
//! turn.)
// End of the generated card header.
// Provisional (unread ce4c66ce7122, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NinjaOfTheHand
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .power_up()
        .effect(&sequence(&[
            discard(each_opponent(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .card();
