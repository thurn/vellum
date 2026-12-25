// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydromorph Gull {3}{U}{U}
//! Creature — Elemental Bird, 3/3
//!
//! Flying
//! {U}, Sacrifice this creature: Counter target spell that targets a creature you control.
// End of the generated card header.
// Provisional (unread 6b46f8072991, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HydromorphGull
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    }),
                    only: false,
                },
            ))
            .effect(&counter(target())),
    ])
    .card();
