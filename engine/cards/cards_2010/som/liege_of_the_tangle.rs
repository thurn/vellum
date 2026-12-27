// Generated from the card store by `just card header`: notes go below the end marker.
//! Liege of the Tangle {6}{G}{G}
//! Creature — Elemental, 8/8
//!
//! Trample
//! Whenever this creature deals combat damage to a player, you may choose any number of target
//! lands you control and put an awakening counter on each of them. Each of those lands is an 8/8
//! green Elemental creature for as long as it has an awakening counter on it. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiegeOfTheTangle
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[land(), yours()]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Awakening, 1),
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                        Modification::SetColors(Colors::GREEN),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::WhileAffectedHas(CounterKind::Awakening),
                ),
            ])),
    ])
    .card();
