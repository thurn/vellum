// Generated from the card store by `just card header`: notes go below the end marker.
//! Shang-Chi, Martial Mentor {3}{G}{G}
//! Legendary Creature — Human Warrior Hero, 4/4
//!
//! If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1
//! counters are put on that creature instead.
//! Power-up — {5}{G}{G}: Put three +1/+1 counters on Shang-Chi. (Activate each power-up ability
//! only once. Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShangChiMartialMentor
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &creature_you_control(),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Multiply(2),
        )),
        Ability::activated(Cost::mana(mana("{5}{G}{G}")))
            .power_up()
            .effect(&add_counters(this(), CounterKind::PlusOne, 3)),
    ])
    .card();
