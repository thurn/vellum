// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Destiny {3}{G}
//! Instant
//!
//! As an additional cost to cast this spell, reveal a creature card from your hand.
//! You gain life equal to the revealed card's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_IN_HAND: Objects = Objects::All {
    zone: Zone::Hand,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};
const REVEALED_VALUE: Amount = Amount::ManaValue(Objects::Paid(CostAction::Choose));
pub static CARD: CardDef = Printed::LivingDestiny
    .additional_cost(&[CostPart::choose(&CREATURE_IN_HAND)])
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: REVEALED_VALUE,
    })])
    .card();
