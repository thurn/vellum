// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Plunder {U/B}{U/B}{U/B}{U/B}
//! Instant
//!
//! You may cast target instant or sorcery card from an opponent's graveyard without paying its mana
//! cost.
// End of the generated card header.
// Provisional (unread 8240b8d091d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryPlunder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                Filter::Owned(&Players::EachOpponent),
            ]),
        ))
        .effect(&may_cast_on(you(), target(), &CastTerms::FREE))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
