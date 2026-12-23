// Generated from the card store by `just card header`: notes go below the end marker.
//! Defibrillating Current {2/R}{2/W}{2/B}
//! Sorcery
//!
//! Defibrillating Current deals 4 damage to target creature or planeswalker and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefibrillatingCurrent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            gain_life(you(), 2),
        ]))])
    .card();
