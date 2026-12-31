// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Machinist {1}{U}
//! Creature — Human Wizard Artificer, 1/1
//!
//! {T}: Add {C}{C}. Spend this mana only to activate abilities of artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to activate abilities of artifacts."
static ARTIFACT_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
    rider: None,
};

pub static CARD: CardDef = Printed::SoldeviMachinist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ARTIFACT_ABILITIES)
    ])
    .card();
