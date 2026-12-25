// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Arcanist {1}{U}
//! Creature — Merfolk Wizard, 1/3
//!
//! {T}: Add {C}. Spend this mana only to cast an instant or sorcery spell.
// End of the generated card header.
// Provisional (unread 20c1433f5304, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::VodalianArcanist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&SPENT_ONLY_0)
    ])
    .card();
