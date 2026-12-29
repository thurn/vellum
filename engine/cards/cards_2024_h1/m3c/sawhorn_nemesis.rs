// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawhorn Nemesis {3}{R}
//! Creature — Dinosaur, 2/4
//!
//! As this creature enters, choose a player.
//! If a source would deal damage to the chosen player or a permanent they control, it deals double
//! that damage instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SawhornNemesis
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
        Ability::replacing(&damage_times(
            &const {
                DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Both(
                        Players::Chosen,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Whose(&Players::Chosen),
                        },
                    )),
                    combat: None,
                }
            },
            2,
        )),
    ])
    .card();
