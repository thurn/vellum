// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Unknowable {1}{U}
//! Creature — Human Wizard, 0/4
//!
//! {T}: Add {C}. Spend this mana only to cast a colorless spell or to activate an ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfTheUnknowable
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&ManaRestriction {
            cast: Filter::Colorless,
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Any),
            rider: None,
        }),
    ])
    .card();
