// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilanra, Caller of Wirewood {2}{G}
//! Legendary Creature — Elf Druid, 1/2
//!
//! {T}: Add {G}. When you spend this mana to cast a spell with mana value 6 or greater, draw a
//! card.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Mana that draws a card when it casts a spell with mana value 6 or greater.
static BIG_SPELL_DRAWS: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: mana_value_at_least(6),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = Printed::GilanraCallerOfWirewood
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&BIG_SPELL_DRAWS),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(1).says_you_spend()])
    .card();
