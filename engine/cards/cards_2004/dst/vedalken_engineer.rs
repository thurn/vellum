// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Engineer {1}{U}
//! Creature — Vedalken Artificer, 1/1
//!
//! {T}: Add two mana of any one color. Spend this mana only to cast artifact spells or activate
//! abilities of artifacts.
// End of the generated card header.
// Provisional (unread c2431e174046, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenEngineer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::ARTIFACT),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
            rider: None,
        }),
    ])
    .card();
