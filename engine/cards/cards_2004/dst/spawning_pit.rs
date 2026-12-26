// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawning Pit {2}
//! Artifact
//!
//! Sacrifice a creature: Put a charge counter on this artifact.
//! {1}, Remove two charge counters from this artifact: Create a 2/2 colorless Spawn artifact
//! creature token.
// End of the generated card header.
// Provisional (unread e15a8b4677ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPAWN: CardDef = unprinted_token(
    "Spawn Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Spawn]),
    Colors::NONE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::SpawningPit
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_n(CounterKind::Charge, 2)],
        ))
        .effect(&create_tokens(you(), &SPAWN, 1)),
    ])
    .card()
    .creating(&[&SPAWN]);
