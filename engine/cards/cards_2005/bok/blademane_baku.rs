// Generated from the card store by `just card header`: notes go below the end marker.
//! Blademane Baku {1}{R}
//! Creature — Spirit, 1/1
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! {1}, Remove X ki counters from this creature: For each counter removed, this creature gets +2/+0
//! until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlademaneBaku
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1))),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::remove_x(CounterKind::Ki)])).effect(
            &modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Times(2, &Amount::X),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
