// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamity of the Titans {4}{C}{C}
//! Sorcery
//!
//! As an additional cost to cast this spell, reveal a colorless creature card from your hand.
//! Exile each creature and planeswalker with mana value less than the revealed card's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalamityOfTheTitans
    .additional_cost(&[CostPart::reveal(Filter::All(&[
        creature(),
        Filter::Colorless,
    ]))])
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        Filter::stat(
            Stat::ManaValue,
            Comparison::LessThan,
            StatValue::Amount(&Amount::ManaValue(Objects::Paid(CostAction::Reveal))),
        ),
    ]))))])
    .card();
