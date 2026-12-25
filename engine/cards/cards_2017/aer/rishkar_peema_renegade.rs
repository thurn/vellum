// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishkar, Peema Renegade {2}{G}
//! Legendary Creature — Elf Druid, 2/2
//!
//! When Rishkar enters, put a +1/+1 counter on each of up to two target creatures.
//! Each creature you control with a counter on it has "{T}: Add {G}."
// End of the generated card header.
// Provisional (unread 83827203e148, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishkarPeemaRenegade
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
