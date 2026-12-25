// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Peeper {1}{U}
//! Creature — Eye, 2/1
//!
//! {T}: Add {U}. Spend this mana only to cast an enchantment spell, unlock a door, or turn a
//! permanent face up.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOR_ENCHANTMENTS_AND_SPECIAL_ACTIONS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ENCHANTMENT),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::UNLOCK_DOOR.union(ActionSet::TURN_FACE_UP)),
    rider: None,
};

pub static CARD: CardDef = Printed::CreepingPeeper
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))
        .spent_only(&FOR_ENCHANTMENTS_AND_SPECIAL_ACTIONS)])
    .card();
