// Generated from the card store by `just card header`: notes go below the end marker.
//! Humble Naturalist {1}{G}
//! Creature — Human Druid, 1/3
//!
//! {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
// End of the generated card header.
// Provisional (unread 9df73d2cb81c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HumbleNaturalist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
