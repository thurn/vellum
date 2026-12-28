// Generated from the card store by `just card header`: notes go below the end marker.
//! Muddle the Mixture {U}{U}
//! Instant
//!
//! Counter target instant or sorcery spell.
//! Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuddleTheMixture
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))
            .effect(&counter(target())),
        Ability::transmute(mana("{1}{U}{U}")),
    ])
    .card();
