// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyre-Sledge Arsonist {2}{R}
//! Creature — Lizard Shaman, 2/2
//!
//! {1}, {T}: This creature deals X damage to any target, where X is the number of permanents you've
//! sacrificed this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const SACRIFICED: Amount = Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn);

pub static CARD: CardDef = Printed::PyreSledgeArsonist
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: SACRIFICED,
            }),
    ])
    .card();
