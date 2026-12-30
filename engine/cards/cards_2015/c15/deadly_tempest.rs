// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Tempest {4}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. Each player loses life equal to the number of creatures they controlled
//! that were destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures they controlled", of the player who loses the life.
const THEIR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::ThatPlayer),
]);

pub static CARD: CardDef = Printed::DeadlyTempest
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        for_each_player(
            each_player(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::DestroyedMatching(&THEIR_CREATURES),
            },
        ),
    ]))])
    .card();
