// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the Impostor {1}{G}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Put a +1/+1 counter on up to one target creature.
//! III — Exile a creature with the greatest power among creatures target opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREATEST: Filter = Filter::All(&[
    creature(),
    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
]);

pub static CARD: CardDef = Printed::FallOfTheImpostor
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents_controlled_by(&target_player(), GREATEST),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ])),
    ])
    .card();
