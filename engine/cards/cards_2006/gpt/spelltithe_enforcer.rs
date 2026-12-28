// Generated from the card store by `just card header`: notes go below the end marker.
//! Spelltithe Enforcer {3}{W}{W}
//! Creature — Elephant Wizard, 3/3
//!
//! Whenever an opponent casts a spell, that player sacrifices a permanent of their choice unless
//! they pay {1}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpelltitheEnforcer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(
            &unless_pays(
                &sacrifice_chosen(that_player(), Filter::Any, 1),
                that_player(),
                mana("{1}"),
            ),
        ),
    ])
    .card();
