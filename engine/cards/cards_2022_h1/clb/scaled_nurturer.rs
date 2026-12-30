// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaled Nurturer {1}{G}
//! Creature — Dragon Druid, 0/2
//!
//! {T}: Add {G}. When you spend this mana to cast a Dragon creature spell, you gain 2 life.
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

pub static CARD: CardDef = Printed::ScaledNurturer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&WHEN_SPENT_ON_A_DRAGON),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&gain_life(you(), 2)),
    ])
    .wordings(&[Wording::of(1).says_you_spend().says_you()])
    .card();
