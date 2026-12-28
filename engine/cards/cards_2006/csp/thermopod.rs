// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermopod {4}{R}
//! Snow Creature — Slug, 4/3
//!
//! {S}: This creature gains haste until end of turn. ({S} can be paid with one mana from a snow
//! source.)
//! Sacrifice a creature: Add {R}.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thermopod
    .abilities(&[
        Ability::activated(Cost::mana(mana("{S}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(creature())]),
            ManaSet::of(ManaColor::Red, 1),
        ),
    ])
    .card();
