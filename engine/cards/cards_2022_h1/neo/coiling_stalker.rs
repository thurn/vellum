// Generated from the card store by `just card header`: notes go below the end marker.
//! Coiling Stalker {1}{G}
//! Creature — Snake Ninja, 2/1
//!
//! Ninjutsu {1}{G} ({1}{G}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature
//! you control that doesn't have a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoilingStalker
    .abilities(&[
        Ability::ninjutsu(mana("{1}{G}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::WithCounter(Some(CounterKind::PlusOne))),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
