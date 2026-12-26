// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokkos, Apex of Forever {2}{B}{G}{U}
//! Legendary Creature — Nightmare Beast Elemental, 6/6
//!
//! Mutate {2}{U/B}{G}{G} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Trample
//! You may cast this card from your graveyard using its mutate ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokkosApexOfForever
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cast_self_using(Zone::Graveyard, OptionKind::Mutate),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{U/B}{G}{G}"), 1)])
    .card();
