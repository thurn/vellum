// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullmane Baku {3}{B}{B}
//! Creature — Spirit, 2/1
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! {1}, {T}, Remove X ki counters from this creature: Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (unread ecea1449c7cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullmaneBaku
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1))),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::Ki)],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
