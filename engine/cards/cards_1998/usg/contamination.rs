// Generated from the card store by `just card header`: notes go below the end marker.
//! Contamination {2}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a creature.
//! If a land is tapped for mana, it produces {B} instead of any other type and amount.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Contamination
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
        )),
        Ability::mana_change(&ManaChange::ReplaceIfAtLeast {
            tapped: Filter::Types(Types::LAND),
            min_amount: 1,
            replacement: ManaSet::one(ManaColor::Black),
        }),
    ])
    .card();
