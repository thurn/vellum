// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsidian Obelisk {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a multicolored spell.
// End of the generated card header.
// Provisional (unread 09e3e7a0ffa7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsidianObelisk
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Multicolored,
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
