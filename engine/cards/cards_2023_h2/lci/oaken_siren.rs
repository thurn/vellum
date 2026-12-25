// Generated from the card store by `just card header`: notes go below the end marker.
//! Oaken Siren {1}{U}
//! Artifact Creature — Siren Pirate, 1/2
//!
//! Flying, vigilance
//! {T}: Add {U}. Spend this mana only to cast an artifact spell or activate an ability of an
//! artifact source.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OakenSiren
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
    ])
    .card();
