// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrage Tyrant {4}{R}
//! Creature — Eldrazi, 5/3
//!
//! Devoid (This card has no color.)
//! {2}{R}, Sacrifice another colorless creature: This creature deals damage equal to the sacrificed
//! creature's power to any target.
// End of the generated card header.
// Provisional (unread 4f08b6758f89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BarrageTyrant
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[CostPart::sacrifice_another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colorless,
        ]))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
