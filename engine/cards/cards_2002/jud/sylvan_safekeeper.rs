// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Safekeeper {G}
//! Creature — Human Wizard, 1/1
//!
//! Sacrifice a land: Target creature you control gains shroud until end of turn. (It can't be the
//! target of spells or abilities.)
// End of the generated card header.
// Provisional (unread e1d17e668f17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanSafekeeper
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
