// Generated from the card store by `just card header`: notes go below the end marker.
//! Singe {R}
//! Instant
//!
//! Singe deals 1 damage to target creature. That creature becomes black until end of turn.
// End of the generated card header.
// Provisional (unread c0ee173583db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Singe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            modify(
                target(),
                &[Modification::SetColors(Colors::BLACK)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
