// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarmyard
//! Land
//!
//! {T}: Add {C}.
//! {T}: Regenerate target Insect, Rat, Spider, or Squirrel. (The next time it would be destroyed
//! this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 68f918a34b26, rulings, ui): `just set debt` says what is left to settle.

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
