// Generated from the card store by `just card header`: notes go below the end marker.
//! Fblthp, Knows the Way {X}{G}{G}
//! Legendary Creature — Homunculus Scout, */2
//!
//! Domain — Fblthp's power is equal to the number of basic land types among lands you control.
//! When Fblthp enters, search your library for up to X basic land cards with different names,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FblthpKnowsTheWay
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[land(), yours()])),
            ))],
        })
        .domain(),
        when_enters(&Effect::Search {
            player: you(),
            filter: Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
            count: Amount::X,
            found: Found::DifferentNamesRevealToHand,
        }),
    ])
    .card();
