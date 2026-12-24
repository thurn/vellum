// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancer's Goggles {5}
//! Legendary Artifact
//!
//! {T}: Add {R}. When that mana is spent to cast a red instant or sorcery spell, copy that spell
//! and you may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COPIES_RED_SPELL: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::All(&[instant_or_sorcery(), Filter::Colors(Colors::RED)]),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = Printed::PyromancersGoggles
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&COPIES_RED_SPELL),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
