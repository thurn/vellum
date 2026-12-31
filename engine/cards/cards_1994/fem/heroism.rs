// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroism {2}{W}
//! Enchantment
//!
//! Sacrifice a white creature: For each attacking red creature, prevent all combat damage that
//! would be dealt by that creature this turn unless its controller pays {2}{R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Heroism
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ]))]))
        .effect(&for_each_object(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Colors(Colors::RED),
            ])),
            &unless(
                &prevent_all_combat_damage(Objects::Each, PreventSide::By),
                controller_of(Objects::Each),
                Cost::of(mana("{2}{R}"), &[]),
            ),
        )),
    ])
    .card();
