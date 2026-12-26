// Generated from the card store by `just card header`: notes go below the end marker.
//! Automated Artificer {2}
//! Artifact Creature — Artificer, 1/3
//!
//! {T}: Add {C}. Spend this mana only to activate an ability or cast an artifact spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AutomatedArtificer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Any),
            rider: None,
        }),
    ])
    .card();
