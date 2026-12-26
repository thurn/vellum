// Generated from the card store by `just card header`: notes go below the end marker.
//! Qarsi Deceiver {1}{U}
//! Creature — Snake Wizard, 0/4
//!
//! {T}: Add {C}. Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a
//! manifested creature face up, or pay a morph cost. (A megamorph cost is a morph cost.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_MORPHS: ManaRestriction = ManaRestriction {
    cast: Filter::All(&[Filter::FaceDown, Filter::Types(Types::CREATURE)]),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::MANIFEST_MANA_COST.union(ActionSet::MORPH_COST)),
    rider: None,
};

pub static CARD: CardDef = Printed::QarsiDeceiver
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&FOR_MORPHS)])
    .card();
