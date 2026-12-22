// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke the Firemind {X}{U}{U}{R}
//! Sorcery
//!
//! Choose one —
//! • Draw X cards.
//! • Invoke the Firemind deals X damage to any target.
// End of the generated card header.
// Phase draft 823629dd8faf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::InvokeTheFiremind
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::Draw {
                    player: you(),
                    count: Amount::X,
                },
                &[],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
                &[TargetSpec::any_target()],
            ),
        ],
        spree: false,
    })])
    .card();
