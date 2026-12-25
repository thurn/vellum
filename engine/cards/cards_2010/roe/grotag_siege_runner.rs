// Generated from the card store by `just card header`: notes go below the end marker.
//! Grotag Siege-Runner {1}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! {R}, Sacrifice this creature: Destroy target creature with defender. This creature deals 2
//! damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 97418ef06a7f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrotagSiegeRunner
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::DEFENDER),
                ]),
            ))
            .effect(&sequence(&[
                destroy(target()),
                deal_damage_to(controller_of(target()), 2),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
