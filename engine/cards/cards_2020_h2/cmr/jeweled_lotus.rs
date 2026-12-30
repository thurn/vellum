// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeweled Lotus {0}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Add three mana of any one color. Spend this mana only to cast your
//! commander.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COMMANDER_MANA: ManaRestriction = ManaRestriction {
    cast: Filter::YOUR_COMMANDER_CARD,
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::JeweledLotus
    .abilities(&[
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(3)).spent_only(&COMMANDER_MANA)
    ])
    .card();
