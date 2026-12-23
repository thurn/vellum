// Generated from the card store by `just card header`: notes go below the end marker.
//! Extended Absence {3}{B}
//! Instant
//!
//! Exile target creature or planeswalker. Extended Absence deals 1 damage to each opponent and you
//! gain 1 life.
// End of the generated card header.
// Phase draft 58dae11714ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtendedAbsence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ]))])
    .card();
