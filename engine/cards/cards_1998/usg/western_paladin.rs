// Generated from the card store by `just card header`: notes go below the end marker.
//! Western Paladin {2}{B}{B}
//! Creature — Phyrexian Zombie Knight, 3/3
//!
//! {B}{B}, {T}: Destroy target white creature.
// End of the generated card header.
// Phase draft a8c915fb4e4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WesternPaladin
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
