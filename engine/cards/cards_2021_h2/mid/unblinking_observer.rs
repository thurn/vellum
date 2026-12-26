// Generated from the card store by `just card header`: notes go below the end marker.
//! Unblinking Observer {1}{U}
//! Creature — Homunculus, 2/1
//!
//! {T}: Add {U}. Spend this mana only to pay a disturb cost or cast an instant or sorcery spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to pay a disturb cost or cast an instant or sorcery spell."
static SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    from: ZoneSet::ALL,
    also: AlsoPays::Disturb,
    rider: None,
};

pub static CARD: CardDef = Printed::UnblinkingObserver
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&SPELLS)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
