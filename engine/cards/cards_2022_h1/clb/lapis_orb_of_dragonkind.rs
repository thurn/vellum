// Generated from the card store by `just card header`: notes go below the end marker.
//! Lapis Orb of Dragonkind {2}{U}
//! Artifact
//!
//! {T}: Add {U}. When you spend this mana to cast a Dragon creature spell, scry 2. (Look at the top
//! two cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WHEN_SPENT_ON_A_DRAGON: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::All(&[creature(), Filter::Subtype(Subtype::Dragon)]),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = Printed::LapisOrbOfDragonkind
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&WHEN_SPENT_ON_A_DRAGON),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&scry(you(), 2)),
    ])
    .wordings(&[Wording::of(1).says_you_spend()])
    .card();
