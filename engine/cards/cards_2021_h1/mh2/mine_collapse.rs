// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Collapse {3}{R}
//! Instant
//!
//! If it's your turn, you may sacrifice a Mountain rather than pay this spell's mana cost.
//! Mine Collapse deals 5 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineCollapse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .casting(&[CastingOption::alternative_if(
        &Condition::TurnOf(Players::You),
        ManaCost::NONE,
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Mountain))],
    )])
    .card();
