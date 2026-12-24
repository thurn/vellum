// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidisi, Regent of the Mire {1}{B}
//! Legendary Creature — Zombie Snake Warlock, 1/3
//!
//! {T}, Sacrifice a creature you control with mana value X other than Sidisi: Return target
//! creature card with mana value X plus 1 from your graveyard to the battlefield. Activate only as
//! a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidisiRegentOfTheMire
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_another(Filter::All(&[creature(), mana_value_is_x()])),
    ]))
    .x_from_cost()
    .as_a_sorcery()
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        creature(),
        yours(),
        mana_value_is_x_plus(1),
    ])))
    .effect(&return_to_battlefield(target()))])
    .card();
