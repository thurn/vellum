// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarmyard
//! Land
//!
//! {T}: Add {C}.
//! {T}: Regenerate target Insect, Rat, Spider, or Squirrel. (The next time it would be destroyed
//! this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft 68f918a34b26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Swarmyard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Insect),
                    Filter::Subtype(Subtype::Rat),
                    Filter::Subtype(Subtype::Spider),
                    Filter::Subtype(Subtype::Squirrel),
                ]),
            ))
            .effect(&regenerate(target())),
    ])
    .card();
