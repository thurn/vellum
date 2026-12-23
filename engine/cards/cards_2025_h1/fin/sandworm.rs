// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandworm {4}{R}
//! Creature — Worm, 5/4
//!
//! Haste
//! When this creature enters, destroy target land. Its controller may search their library for a
//! basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::Sandworm
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(land()))
        .effect(&sequence(&[
            destroy(target()),
            may(
                its_controller(),
                &search(its_controller(), BASIC_LAND, Found::OntoBattlefieldTapped),
            ),
        ]))])
    .card();
