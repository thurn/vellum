// Generated from the card store by `just card header`: notes go below the end marker.
//! Brave Brawler {1}{W}
//! Creature — Human Warrior Hero, 2/1
//!
//! Lifelink
//! Power-up — {4}{W}: Put two +1/+1 counters on this creature. (Activate each power-up ability only
//! once. Reduce the cost by its mana cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread fef434d5227f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraveBrawler
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{W}")))
        .power_up()
        .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();
