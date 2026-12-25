// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Sadist {B}
//! Creature — Human Assassin, 1/1
//!
//! {B}, {T}, Pay 1 life: Put a +1/+1 counter on this creature.
//! {2}{B}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to target creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelSadist
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::Life(1)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::X,
        }),
    ])
    .card();
