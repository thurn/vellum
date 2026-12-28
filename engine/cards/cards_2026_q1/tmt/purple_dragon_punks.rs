// Generated from the card store by `just card header`: notes go below the end marker.
//! Purple Dragon Punks {1}{R}
//! Creature — Human Rogue, 2/2
//!
//! {T}: Add {R}. Spend this mana only to cast an artifact spell or to activate an ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurpleDragonPunks
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Any),
            rider: None,
        }),
    ])
    .card();
