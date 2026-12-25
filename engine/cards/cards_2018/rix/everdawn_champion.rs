// Generated from the card store by `just card header`: notes go below the end marker.
//! Everdawn Champion {1}{W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Prevent all combat damage that would be dealt to this creature.
// End of the generated card header.
// Provisional (unread 3890abe43276, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::EverdawnChampion
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::This)),
            combat: Some(true),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
