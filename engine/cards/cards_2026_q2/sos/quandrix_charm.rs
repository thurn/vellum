// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Charm {G}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell unless its controller pays {2}.
//! • Destroy target enchantment.
//! • Target creature has base power and toughness 5/5 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
            &[TargetSpec::spell()],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(5),
                    &Amount::Fixed(5),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
