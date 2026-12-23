// Generated from the card store by `just card header`: notes go below the end marker.
//! White Lotus Hideout
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a Lesson or Shrine spell.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSON_OR_SHRINE: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[
        Filter::Subtype(Subtype::Lesson),
        Filter::Subtype(Subtype::Shrine),
    ]),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::WhiteLotusHideout
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&LESSON_OR_SHRINE),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
