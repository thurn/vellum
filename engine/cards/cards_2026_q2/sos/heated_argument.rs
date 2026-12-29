// Generated from the card store by `just card header`: notes go below the end marker.
//! Heated Argument {4}{R}
//! Instant
//!
//! Heated Argument deals 6 damage to target creature. You may exile a card from your graveyard. If
//! you do, Heated Argument also deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatedArgument
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::exile(1, Zone::Graveyard, Filter::Any)]),
            ),
            if_then(
                Condition::Did,
                &Effect::DealDamage {
                    to: Recipients::Players(Players::ControllerOf(target())),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .card();
