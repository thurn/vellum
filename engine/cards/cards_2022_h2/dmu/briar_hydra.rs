// Generated from the card store by `just card header`: notes go below the end marker.
//! Briar Hydra {5}{G}
//! Creature — Plant Hydra, 6/6
//!
//! Trample
//! Domain — Whenever this creature deals combat damage to a player, put X +1/+1 counters on target
//! creature you control, where X is the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (unread 728a1d9892f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BriarHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .domain()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            }),
    ])
    .card();
