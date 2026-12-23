// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Begets Life {5}{B}{G}{U}
//! Sorcery
//!
//! Destroy all creatures and enchantments. Draw a card for each permanent destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathBegetsLife
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(
            Types::CREATURE.union(Types::ENCHANTMENT),
        ))),
        Effect::Draw {
            player: Players::You,
            count: Amount::ThatMany,
        },
    ]))])
    .card();
