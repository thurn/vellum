// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcum Dagsson {3}{U}
//! Legendary Creature — Human Artificer, 2/2
//!
//! {T}: Target artifact creature's controller sacrifices it. That player may search their library
//! for a noncreature artifact card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE: Filter = Filter::All(&[Filter::Types(Types::ARTIFACT), noncreature()]);

pub static CARD: CardDef = Printed::ArcumDagsson
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            creature(),
        ])))
        .effect(&sequence(&[
            sacrifice(target()),
            may(
                its_controller(),
                &search(its_controller(), NONCREATURE, Found::OntoBattlefield),
            ),
        ]))])
    .card();
