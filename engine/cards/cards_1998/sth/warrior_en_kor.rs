// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior en-Kor {W}{W}
//! Creature — Kor Warrior Knight, 2/2
//!
//! {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target
//! creature you control instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorEnKor
    .abilities(&[Ability::activated(Cost::mana(mana("{0}")))
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
        .effect(&redirect_next_from_this(1, target()))])
    .card();
