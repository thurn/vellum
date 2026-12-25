// Generated from the card store by `just card header`: notes go below the end marker.
//! Blot Out {2}{B}
//! Instant
//!
//! Target opponent exiles a creature or planeswalker they control with the greatest mana value
//! among creatures and planeswalkers they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

const GREATEST: Filter = Filter::All(&[
    Filter::Types(CREATURE_OR_PLANESWALKER),
    Filter::GreatestOfController(Stat::ManaValue, CREATURE_OR_PLANESWALKER),
]);

pub static CARD: CardDef = Printed::BlotOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), GREATEST),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
        ]))])
    .card();
