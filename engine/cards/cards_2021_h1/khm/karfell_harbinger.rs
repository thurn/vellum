// Generated from the card store by `just card header`: notes go below the end marker.
//! Karfell Harbinger {1}{U}
//! Creature — Zombie Wizard, 1/3
//!
//! {T}: Add {U}. Spend this mana only to foretell a card from your hand or cast an instant or
//! sorcery spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_FORETELLING: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::FORETELL),
    rider: None,
};

pub static CARD: CardDef = Printed::KarfellHarbinger
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&FOR_FORETELLING)])
    .card();
