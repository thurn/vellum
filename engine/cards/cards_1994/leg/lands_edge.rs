// Generated from the card store by `just card header`: notes go below the end marker.
//! Land's Edge {1}{R}{R}
//! World Enchantment
//!
//! Discard a card: If the discarded card was a land card, this enchantment deals 2 damage to target
//! player or planeswalker. Any player may activate this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LandsEdge
    .abilities(&[
        Ability::activated(Cost::part(&CostPart::discard(Filter::Any)))
            .any_player()
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Discard),
                    Filter::Types(Types::LAND),
                ),
                &deal_damage_to_any_target(2),
            )),
    ])
    .card();
