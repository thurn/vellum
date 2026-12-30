// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Roaring Blades {5}{R}{R}{R}
//! Legendary Creature — Spirit, 7/4
//!
//! Myojin of Roaring Blades enters with an indestructible counter on it if you cast it from your
//! hand.
//! Remove an indestructible counter from Myojin of Roaring Blades: It deals 7 damage to each of up
//! to three targets.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyojinOfRoaringBlades
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Indestructible,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(
            CounterKind::Indestructible,
        )]))
        .target(&TargetSpec::any_target().range(0, 3))
        .effect(&deal_damage_to_any_target(7)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
