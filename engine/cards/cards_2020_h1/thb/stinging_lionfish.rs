// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Lionfish {1}{U}
//! Enchantment Creature — Fish, 2/1
//!
//! Whenever you cast your first spell during each opponent's turn, you may tap or untap target
//! nonland permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingLionfish
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Not(&Filter::Types(Types::LAND)),
    ))
    .effect(&may(
        you(),
        &if_else(
            Condition::Is(target(), Filter::Tapped),
            &Effect::Untap(target()),
            &Effect::Tap(target()),
        ),
    ))])
    .card();
