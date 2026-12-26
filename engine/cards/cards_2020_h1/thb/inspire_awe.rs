// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspire Awe {3}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn except combat damage that would be dealt
//! by enchanted creatures and enchantment creatures. Scry 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Every creature that is neither enchanted nor an enchantment.
const NEITHER_ENCHANTED_NOR_ENCHANTMENT: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::AnyOf(&[
        Filter::Enchanted { ours: false },
        Filter::Types(Types::ENCHANTMENT),
    ])),
]);

pub static CARD: CardDef = Printed::InspireAwe
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_all_combat_damage(
            permanents(NEITHER_ENCHANTED_NOR_ENCHANTMENT),
            PreventSide::By,
        ),
        scry(you(), 2),
    ]))])
    .card();
