// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixalli's Lorekeeper {G}
//! Creature — Human Druid, 1/1
//!
//! {T}: Add one mana of any color. Spend this mana only to cast a Dinosaur spell or activate an
//! ability of a Dinosaur source.
// End of the generated card header.
// Provisional (unread 4bf3abb9513b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IxallisLorekeeper
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Dinosaur),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOfSources(&Filter::Subtype(Subtype::Dinosaur)),
            rider: None,
        }),
    ])
    .card();
