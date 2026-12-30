// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Dark Rites {B}
//! Creature — Vampire Cleric, 1/1
//!
//! {T}, Sacrifice another creature: Add {B}{B}{B}. Spend this mana only to cast Vampire, Cleric,
//! and/or Demon spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfDarkRites
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::sacrifice_another(creature())]),
        ManaSet::of(ManaColor::Black, 3),
    )
    .spent_only(&ManaRestriction {
        cast: Filter::AnyOf(&[
            Filter::Subtype(Subtype::Vampire),
            Filter::Subtype(Subtype::Cleric),
            Filter::Subtype(Subtype::Demon),
        ]),
        from: ZoneSet::ALL,
        also: AlsoPays::Nothing,
        rider: None,
    })])
    .card();
