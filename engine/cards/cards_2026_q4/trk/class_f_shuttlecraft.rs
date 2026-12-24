// Generated from the card store by `just card header`: notes go below the end marker.
//! Class-F Shuttlecraft {3}
//! Artifact — Spacecraft, 2/4
//!
//! {T}: Add one mana of any color.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying, vigilance
// End of the generated card header.
// Provisional (unread f2393e8d4b59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClassFShuttlecraft
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .card();
