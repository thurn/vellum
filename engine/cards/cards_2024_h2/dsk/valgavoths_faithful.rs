// Generated from the card store by `just card header`: notes go below the end marker.
//! Valgavoth's Faithful {B}
//! Creature — Human Cleric, 1/1
//!
//! {3}{B}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValgavothsFaithful
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ])))
            .effect(&return_to_battlefield(target()))
            .as_a_sorcery(),
    ])
    .card();
