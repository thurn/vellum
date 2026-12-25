// Generated from the card store by `just card header`: notes go below the end marker.
//! Bold Biochemist {1}{U}
//! Creature — Human Scientist, 1/3
//!
//! Power-up — {5}{U}: Put a +1/+1 counter on this creature and draw two cards. (Activate each
//! power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread 7169cbb04e4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoldBiochemist
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{U}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
