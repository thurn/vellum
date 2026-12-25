// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Charm {B}
//! Instant
//!
//! Choose one —
//! • Midnight Charm deals 1 damage to target creature and you gain 1 life.
//! • Target creature gains first strike until end of turn.
//! • Tap target creature.
// End of the generated card header.
// Provisional (unread 85fbb4ed5222, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                gain_life(you(), 1),
            ]),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
    ]))])
    .card();
