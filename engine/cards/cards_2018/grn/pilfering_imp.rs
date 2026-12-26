// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilfering Imp {B}
//! Creature — Imp, 1/1
//!
//! Flying
//! {1}{B}, {T}, Sacrifice this creature: Target opponent reveals their hand. You choose a nonland
//! card from it. That player discards that card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilferingImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        reveal(hand_of(&target_player())),
        choose(
            you(),
            cards_in(Zone::Hand, &target_player(), nonland()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        discard_cards(those()),
    ]))])
    .card();
