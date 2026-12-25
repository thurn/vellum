// Generated from the card store by `just card header`: notes go below the end marker.
//! Enchanted Being {1}{W}{W}
//! Creature — Human, 2/2
//!
//! Prevent all combat damage that would be dealt to this creature by enchanted creatures.
// End of the generated card header.
// Provisional (unread 8ed1bc7ccf32, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::EnchantedBeing
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Enchanted { ours: false },
            ]),
            to: Some(Recipients::Permanents(Objects::This)),
            combat: Some(true),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
