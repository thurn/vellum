// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Under Pressure {2}{B}
//! Instant
//!
//! Target opponent sacrifices a creature or planeswalker with the greatest mana value among
//! creatures and planeswalkers they control. You gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

pub static CARD: CardDef = Printed::BreakUnderPressure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(
                target_player(),
                Filter::All(&[
                    Filter::Types(CREATURE_OR_PLANESWALKER),
                    Filter::GreatestOfController(Stat::ManaValue, CREATURE_OR_PLANESWALKER),
                ]),
                1,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
