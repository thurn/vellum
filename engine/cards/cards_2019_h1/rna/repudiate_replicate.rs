// Generated from the card store by `just card header`: notes go below the end marker.
//! Repudiate {G/U}{G/U}
//! Instant
//!
//! Counter target activated or triggered ability. (Mana abilities can't be targeted.)
//!
//! Replicate {1}{G}{U}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control.
// End of the generated card header.
// Provisional (unread 8df1712e3797, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RepudiateReplicate,
    PrintedShape::Repudiate,
    &[
        Printed::Repudiate.abilities(&[Ability::spell()
            .target(&TargetSpec::ability())
            .effect(&counter(target()))]),
        Printed::Replicate.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&create_copy(you(), target()))]),
    ],
);
