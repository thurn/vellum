// Generated from the card store by `just card header`: notes go below the end marker.
//! Somberwald Sage {2}{G}
//! Creature — Human Druid, 0/1
//!
//! {T}: Add three mana of any one color. Spend this mana only to cast creature spells.
// End of the generated card header.
// Provisional (unread dadd5cc8ab34, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomberwaldSage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(3)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
