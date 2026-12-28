// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravestorm {B}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, target opponent may exile a card from their graveyard. If that
//! player doesn't, you may draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravestorm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may_pay_cost(
                    target_player(),
                    Cost::part(&CostPart::exile(1, Zone::Graveyard, Filter::Any)),
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &may(you(), &draw(you(), 1)),
                ),
            ])),
    ])
    .card();
