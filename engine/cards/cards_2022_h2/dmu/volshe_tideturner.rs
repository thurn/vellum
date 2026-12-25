// Generated from the card store by `just card header`: notes go below the end marker.
//! Volshe Tideturner {1}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! {T}: Add {U}. Spend this mana only to cast an instant or sorcery spell or a kicked spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to cast an instant or sorcery spell or a kicked spell."
static SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::WasKicked,
    ]),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::VolsheTideturner
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&SPELLS)])
    .card();
