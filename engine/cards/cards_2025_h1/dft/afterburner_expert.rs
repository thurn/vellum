// Generated from the card store by `just card header`: notes go below the end marker.
//! Afterburner Expert {2}{G}
//! Creature — Goblin Artificer, 4/2
//!
//! Exhaust — {2}{G}{G}: Put two +1/+1 counters on this creature. (Activate each exhaust ability
//! only once.)
//! Whenever you activate an exhaust ability, return this card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AfterburnerExpert
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}{G}")))
            .effect(&add_counters(this(), CounterKind::PlusOne, 2))
            .exhaust(),
        Ability::triggered(&Trigger::activates_exhaust(Players::You))
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();
