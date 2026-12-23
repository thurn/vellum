// Generated from the card store by `just card header`: notes go below the end marker.
//! Oakhollow Village
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {G}. Spend this mana only to cast a creature spell.
//! {G}, {T}: Put a +1/+1 counter on each Frog, Rabbit, Raccoon, or Squirrel you control that
//! entered the battlefield this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::OakhollowVillage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&CREATURE_SPELLS),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Frog),
                    Filter::Subtype(Subtype::Rabbit),
                    Filter::Subtype(Subtype::Raccoon),
                    Filter::Subtype(Subtype::Squirrel),
                ]),
                yours(),
                Filter::EnteredThisTurn,
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
