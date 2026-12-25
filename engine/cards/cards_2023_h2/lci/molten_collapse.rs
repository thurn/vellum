// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Collapse {B}{R}
//! Sorcery
//!
//! Choose one. If you descended this turn, you may choose both instead. (You descended if a
//! permanent card was put into your graveyard from anywhere.)
//! • Destroy target creature or planeswalker.
//! • Destroy target noncreature, nonland permanent with mana value 1 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenCollapse
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(
                    Types::CREATURE.union(Types::PLANESWALKER),
                ))],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    noncreature(),
                    nonland(),
                    mana_value_at_most(1),
                ]))],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: you_descended(),
            max: 2,
            optional: true,
        }),
    )])
    .card();
