// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Shred {3}{B}{B}
//! Sorcery
//!
//! Soul Shred deals 3 damage to target nonblack creature. You gain 3 life.
// End of the generated card header.
// Provisional (unread bdc878cb58a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulShred
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            gain_life(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
