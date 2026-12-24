// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent Specialist {G}
//! Creature — Human Snake Villain, 1/1
//!
//! Deathtouch
//! Power-up — {3}{G}: Put two +1/+1 counters on this creature. (Activate each power-up ability only
//! once. Reduce the cost by its mana cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread 7647248584d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentSpecialist
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .power_up()
        .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();
