// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnelian Orb of Dragonkind {2}{R}
//! Artifact
//!
//! {T}: Add {R}. If that mana is spent on a Dragon creature spell, it gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON_HASTE: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Gains {
        spells: Filter::All(&[creature(), Filter::Subtype(Subtype::Dragon)]),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        duration: Duration::EndOfTurn,
    }),
};

pub static CARD: CardDef = Printed::CarnelianOrbOfDragonkind
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&DRAGON_HASTE)])
    .card();
