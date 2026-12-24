// Generated from the card store by `just card header`: notes go below the end marker.
//! Moldering Gym {2}{G}
//! Enchantment — Room
//!
//! When you unlock this door, search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Weight Room {5}{G}
//! Enchantment — Room
//!
//! When you unlock this door, manifest dread, then put three +1/+1 counters on that creature.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::MolderingGymWeightRoom,
    &halves(
        Printed::MolderingGym.abilities(&[when_unlocked(&search(
            you(),
            Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
            Found::OntoBattlefieldTapped,
        ))]),
        Printed::WeightRoom.abilities(&[when_unlocked(&sequence(&[
            manifest_dread(you()),
            add_counters(those(), CounterKind::PlusOne, 3),
        ]))]),
    ),
));
