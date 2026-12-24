// Generated from the card store by `just card header`: notes go below the end marker.
//! Jiang Yanggu, Wildcrafter {2}{G}
//! Legendary Planeswalker — Yanggu, loyalty 3
//!
//! Each creature you control with a +1/+1 counter on it has "{T}: Add one mana of any color."
//! −1: Put a +1/+1 counter on target creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JiangYangguWildcrafter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
