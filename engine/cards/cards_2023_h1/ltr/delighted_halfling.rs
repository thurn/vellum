// Generated from the card store by `just card header`: notes go below the end marker.
//! Delighted Halfling {G}
//! Creature — Halfling Citizen, 1/2
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a legendary spell, and that spell
//! can't be countered.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::This),
    when: When::Never,
};

static LEGENDARY_SPELL: ManaRestriction = ManaRestriction {
    cast: Filter::Supertypes(Supertypes::LEGENDARY),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: Some(Rider::Rule(&CANT_BE_COUNTERED)),
};

pub static CARD: CardDef = Printed::DelightedHalfling
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&LEGENDARY_SPELL),
    ])
    .card();
