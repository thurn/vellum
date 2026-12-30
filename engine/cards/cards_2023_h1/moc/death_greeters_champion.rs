// Generated from the card store by `just card header`: notes go below the end marker.
//! Death-Greeter's Champion {2}{R}
//! Creature — Human Warrior, 2/1
//!
//! Dash {3}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Double strike
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathGreetersChampion
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::dash(),
        backup(&sequence(&backup_effects(
            1,
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        ))),
    ])
    .casting(&[CastingOption::Dash(mana("{3}{R}"))])
    .card();
