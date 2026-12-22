// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermitic Herbalist {G}{U}
//! Creature — Human Druid Ally, 2/3
//!
//! {T}: Add one mana of any color.
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast Lesson spells.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Term;

static FOR_LESSONS: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Lesson),
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::HermiticHerbalist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::each_of(ManaSet::any_color(1).colors, 2)],
        )
        .spent_only(&FOR_LESSONS),
    ])
    .card();
