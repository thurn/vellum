// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Order {2}{G}{G}
//! Creature — Human Wizard, 3/3
//!
//! {G}, {T}, Sacrifice this creature and another green creature: Search your library for a green
//! creature card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREEN_CREATURE: Filter = Filter::All(&[creature(), Filter::Colors(Colors::GREEN)]);

pub static CARD: CardDef = Printed::MagusOfTheOrder
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[
            CostPart::TAP,
            CostPart::SACRIFICE,
            CostPart::sacrifice_another(GREEN_CREATURE),
        ],
    ))
    .effect(&search(you(), GREEN_CREATURE, Found::OntoBattlefield))])
    .card();
