// Generated from the card store by `just card header`: notes go below the end marker.
//! Disaster Radius {5}{R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, reveal a creature card from your hand.
//! Disaster Radius deals X damage to each creature your opponents control, where X is the revealed
//! card's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_IN_HAND: Objects = Objects::All {
    zone: Zone::Hand,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};
const REVEALED_VALUE: Amount = Amount::ManaValue(Objects::Paid(CostAction::Choose));
pub static CARD: CardDef = Printed::DisasterRadius
    .additional_cost(&[CostPart::choose(&CREATURE_IN_HAND)])
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        amount: REVEALED_VALUE,
    })])
    .card();
