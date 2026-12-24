// Generated from the card store by `just card header`: notes go below the end marker.
//! Atarka Efreet {3}{R}
//! Creature — Efreet Shaman, 5/1
//!
//! Megamorph {2}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 117d6c6688be, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtarkaEfreet
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{2}{R}")))])
    .card();
