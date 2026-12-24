// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke the Firemind {X}{U}{U}{R}
//! Sorcery
//!
//! Choose one —
//! • Draw X cards.
//! • Invoke the Firemind deals X damage to any target.
// End of the generated card header.
// Provisional (unread 1cfb229584a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::InvokeTheFiremind
    .abilities(&[Ability::modal(&Modal::choose_one(&[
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
    ]))])
    .card();
