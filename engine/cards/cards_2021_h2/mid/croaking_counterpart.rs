// Generated from the card store by `just card header`: notes go below the end marker.
//! Croaking Counterpart {1}{G}{U}
//! Sorcery
//!
//! Create a token that's a copy of target non-Frog creature, except it's a 1/1 green Frog.
//! Flashback {3}{G}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 8f454647bace, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CroakingCounterpart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Frog)),
            ]),
        ))
        .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{G}{U}"),
        parts: &[],
    }])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::GREEN)),
        CopyChange::CreatureType(Subtype::Frog),
    ])])
    .card();
