// Generated from the card store by `just card header`: notes go below the end marker.
//! Horror of Horrors {3}{B}{B}
//! Enchantment
//!
//! Sacrifice a Swamp: Regenerate target black creature. (The next time that creature would be
//! destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft 3e2483f50192: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorrorOfHorrors
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Swamp,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&regenerate(target())),
    ])
    .card();
