// Generated from the card store by `just card header`: notes go below the end marker.
//! City on Fire {5}{R}{R}{R}
//! Enchantment
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! If a source you control would deal damage to a permanent or player, it deals triple that damage
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIPLES: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::CityOnFire
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::replacing(&damage_times(&TRIPLES, 3))])
    .card();
