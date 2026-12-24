// Generated from the card store by `just card header`: notes go below the end marker.
//! Grab the Prize {1}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards. If the discarded card wasn't a land card, Grab the Prize deals 2 damage to each
//! opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrabThePrize
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        if_then(
            Condition::Not(&Condition::Is(
                Objects::Paid(CostAction::Discard),
                Filter::Types(Types::LAND),
            )),
            &deal_damage_to(each_opponent(), 2),
        ),
    ]))])
    .card();
