// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare of Malice {2}{B}{B}
//! Instant
//!
//! You may sacrifice a nontoken black creature rather than pay this spell's mana cost.
//! Each opponent sacrifices a creature or planeswalker with the greatest mana value among creatures
//! and planeswalkers they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

/// "A creature or planeswalker with the greatest mana value among creatures and planeswalkers
/// they control".
const GREATEST: Filter = Filter::All(&[
    Filter::Types(CREATURE_OR_PLANESWALKER),
    Filter::GreatestOfController(Stat::ManaValue, CREATURE_OR_PLANESWALKER),
]);

pub static CARD: CardDef = Printed::FlareOfMalice
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice(Filter::All(&[
            nontoken(),
            Filter::Colors(Colors::BLACK),
            creature(),
        ]))],
    )])
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(each_opponent(), GREATEST, 1))])
    .card();
