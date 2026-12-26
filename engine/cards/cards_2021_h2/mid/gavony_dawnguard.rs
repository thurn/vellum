// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Dawnguard {1}{W}{W}
//! Creature — Human Soldier, 3/3
//!
//! Ward {1}
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, look at the top four cards of your library. You
//! may reveal a creature card with mana value 3 or less from among them and put it into your hand.
//! Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GavonyDawnguard
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                Filter::Types(Types::CREATURE),
                mana_value_at_most(3),
            ]))),
            LibraryOrder::Any,
        )),
    ])
    .card();
