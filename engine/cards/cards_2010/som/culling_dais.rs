// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Dais {2}
//! Artifact
//!
//! {T}, Sacrifice a creature: Put a charge counter on this artifact.
//! {1}, Sacrifice this artifact: Draw a card for each charge counter on this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingDais
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ]))
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::Charge),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
