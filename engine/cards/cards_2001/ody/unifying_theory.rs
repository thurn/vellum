// Generated from the card store by `just card header`: notes go below the end marker.
//! Unifying Theory {1}{U}
//! Enchantment
//!
//! Whenever a player casts a spell, that player may pay {2}. If the player does, they draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnifyingTheory
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::EachPlayer, Filter::Any) }).effect(
            &sequence(&[
                may_pay(that_player(), ManaCost::generic(2)),
                if_then(Condition::Did, &draw(that_player(), 1)),
            ]),
        ),
    ])
    .card();
