// Generated from the card store by `just card header`: notes go below the end marker.
//! Luxa River Shrine {3}
//! Artifact
//!
//! {1}, {T}: You gain 1 life. Put a brick counter on this artifact.
//! {T}: You gain 2 life. Activate only if there are three or more brick counters on this artifact.
// End of the generated card header.
// Provisional (unread d624c9ab28e8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuxaRiverShrine
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            gain_life(you(), 1),
            add_counters(this(), CounterKind::Brick, 1),
        ])),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Brick),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
