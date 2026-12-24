// Generated from the card store by `just card header`: notes go below the end marker.
//! Extremis Elite {1}{R}
//! Creature — Human Mercenary Villain, 2/2
//!
//! Power-up — {4}{R}: Put two +1/+1 counters on this creature. It deals 1 damage to any target.
//! (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this
//! turn.)
// End of the generated card header.
// Provisional (unread a62560ef1aea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtremisElite
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{R}")))
        .power_up()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            deal_damage_to_any_target(1),
        ]))])
    .card();
