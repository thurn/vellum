// Generated from the card store by `just card header`: notes go below the end marker.
//! Wail of the Nim {2}{B}
//! Instant
//!
//! Choose one —
//! • Regenerate each creature you control.
//! • Wail of the Nim deals 1 damage to each creature and each player.
//! Entwine {B} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WailOfTheNim
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&regenerate(permanents(creature_you_control())), &[]),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(creature())),
                amount: Amount::Fixed(1),
            },
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{B}"),
        parts: &[],
    }])
    .card();
