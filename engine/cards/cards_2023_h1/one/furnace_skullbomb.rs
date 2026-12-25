// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Skullbomb {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Draw a card.
//! {1}{R}, Sacrifice this artifact: Put two oil counters on target artifact or creature you
//! control. Draw a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 8aa55e057c8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceSkullbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Oil, 2),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
