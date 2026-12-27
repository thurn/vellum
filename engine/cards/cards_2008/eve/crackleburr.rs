// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackleburr {1}{U/R}{U/R}
//! Creature — Elemental, 2/2
//!
//! {U/R}{U/R}, {T}, Tap two untapped red creatures you control: This creature deals 3 damage to any
//! target.
//! {U/R}{U/R}, {Q}, Untap two tapped blue creatures you control: Return target creature to its
//! owner's hand. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED: Filter = Filter::All(&[creature(), Filter::Colors(Colors::RED)]);
const BLUE: Filter = Filter::All(&[creature(), Filter::Colors(Colors::BLUE)]);

pub static CARD: CardDef = Printed::Crackleburr
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{U/R}{U/R}"),
            &[CostPart::TAP, CostPart::tap_n(RED, 2)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::of(
            mana("{U/R}{U/R}"),
            &[CostPart::UNTAP, CostPart::untap_n(BLUE, 2)],
        ))
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target())),
    ])
    .card();
