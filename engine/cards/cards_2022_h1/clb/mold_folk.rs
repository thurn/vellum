// Generated from the card store by `just card header`: notes go below the end marker.
//! Mold Folk {1}{B}
//! Creature — Fungus Warrior, 1/1
//!
//! Lifelink
//! Mold Harvest — {1}, Sacrifice another creature or an artifact: Put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static FODDER: Filter = Filter::AnyOf(&[
    Filter::All(&[creature(), Filter::ANOTHER]),
    Filter::Types(Types::ARTIFACT),
]);

pub static CARD: CardDef = Printed::MoldFolk
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::sacrifice(FODDER)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Mold Harvest")])
    .card();
