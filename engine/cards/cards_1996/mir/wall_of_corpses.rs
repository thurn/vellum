// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Corpses {1}{B}
//! Creature — Wall, 0/2
//!
//! Defender (This creature can't attack.)
//! {B}, Sacrifice this creature: Destroy target creature this creature is blocking.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfCorpses
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::BlockedBy, &this()),
            ])))
            .effect(&destroy(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
