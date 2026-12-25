// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Zealot {1}{G}
//! Creature — Elf Druid, 0/4
//!
//! {T}: Add one mana of any color.
//! {T}: Add two mana of any one color. Spend this mana only to turn permanents face up.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_TURNING_FACE_UP: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::TURN_FACE_UP),
    rider: None,
};

pub static CARD: CardDef = Printed::OvergrownZealot
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&FOR_TURNING_FACE_UP),
    ])
    .card();
