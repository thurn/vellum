// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctifier en-Vec {W}{W}
//! Creature — Human Cleric, 2/2
//!
//! Protection from black and from red
//! When this creature enters, exile all cards that are black or red from all graveyards.
//! If a black or red permanent, spell, or card not on the battlefield would be put into a
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Black or red".
static BLACK_OR_RED: Filter = Filter::Colors(Colors::BLACK.union(Colors::RED));

pub static CARD: CardDef = Printed::SanctifierEnVec
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK.union(Colors::RED),
            ))],
        }),
        when_enters(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Colors(Colors::BLACK.union(Colors::RED)),
        })),
        Ability::replacing(&Replacement::put_into(
            &BLACK_OR_RED,
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();
